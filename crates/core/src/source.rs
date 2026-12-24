//! Where samples come from: a USB stick, a network receiver or files.

use crate::state::Problem;
use daboxide_dab::{SAMPLE_RATE, channels};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{Shutdown, SocketAddr, TcpStream, ToSocketAddrs};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

/// Bytes of samples per second.
const BYTES_PER_SECOND: usize = 2 * SAMPLE_RATE as usize;
/// Blocks waiting to be decoded before new ones are dropped, about two seconds.
const BACKLOG: usize = 128;
/// How long to wait for a network receiver. It only serves one listener. DABoxide on another
/// computer lets go of it eight seconds after stopping, and then `rtl_tcp` needs five more.
const PATIENCE: Duration = Duration::from_secs(20);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SourceEvent {
    Ready {
        tuner: String,
        name: String,
        gains: Vec<i32>,
    },
    /// Samples from now on belong to this frequency.
    Tuned(u32),
    /// Samples from now on use this gain.
    Gain(i32),
    Samples(Vec<u8>),
    Failed(Problem),
}

/// Counts blocks on their way to the decoder, so that a slow computer drops samples
/// instead of falling further and further behind.
#[derive(Clone, Default)]
pub struct Backlog(Arc<AtomicUsize>);

impl Backlog {
    pub fn done(&self) {
        self.0.fetch_sub(1, Ordering::Relaxed);
    }

    fn add(&self) -> bool {
        let room = self.0.load(Ordering::Relaxed) < BACKLOG;
        if room {
            self.0.fetch_add(1, Ordering::Relaxed);
        }
        room
    }
}

type Emit = Arc<dyn Fn(SourceEvent) -> bool + Send + Sync>;

/// A running receiver. Dropping it releases the device.
pub struct Source {
    control: Control,
}

enum Control {
    Usb {
        child: Child,
        input: Option<ChildStdin>,
    },
    Network {
        link: Arc<Mutex<Link>>,
        skip: Arc<AtomicUsize>,
        tuned: Arc<AtomicU32>,
        gain: Arc<Mutex<Option<i32>>>,
    },
    Files {
        stop: Arc<AtomicBool>,
        hz: Arc<AtomicU32>,
    },
}

/// The connection to a network receiver, and what it shall do once it answers.
#[derive(Default)]
struct Link {
    stream: Option<TcpStream>,
    ready: bool,
    closed: bool,
    hz: Option<u32>,
    gain: Option<i32>,
}

impl Link {
    fn send(&self, command: u8, value: u32) {
        // A failure shows up as the end of the samples.
        if let Some(stream) = self.stream.as_ref().filter(|_| self.ready) {
            let _ = send(stream, command, value);
        }
    }
}

impl Source {
    /// Starts the helper program for a USB stick.
    pub fn usb(
        helper: &Path,
        serial: Option<&str>,
        backlog: Backlog,
        emit: Emit,
    ) -> io::Result<Self> {
        let mut command = helper_command(helper);
        command.arg("stream");
        if let Some(serial) = serial {
            command.args(["--serial", serial]);
        }
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        let input = child.stdin.take();
        let output = child.stdout.take();
        thread::Builder::new()
            .name("receiver".into())
            .spawn(move || {
                let mut failed = false;
                if let Some(output) = output {
                    failed = read_frames(output, &backlog, &emit).unwrap_or(false);
                }
                if !failed {
                    emit(SourceEvent::Failed(Problem::ReceiverLost));
                }
            })?;
        Ok(Self {
            control: Control::Usb { child, input },
        })
    }

    /// Connects to an `rtl_tcp` server. This may take a while, so it happens in the background.
    pub fn network(address: &str, backlog: Backlog, emit: Emit) -> io::Result<Self> {
        let address = if address.contains(':') {
            address.into()
        } else {
            format!("{address}:1234")
        };
        let link = Arc::new(Mutex::new(Link::default()));
        let skip = Arc::new(AtomicUsize::new(0));
        let tuned = Arc::new(AtomicU32::new(0));
        let gain = Arc::new(Mutex::new(None));
        let shared = (link.clone(), skip.clone(), tuned.clone(), gain.clone());
        thread::Builder::new()
            .name("receiver".into())
            .spawn(move || {
                let (link, skip, tuned, gain) = shared;
                let Ok((mut input, kind)) = greet(&address, &link) else {
                    emit(SourceEvent::Failed(Problem::NetworkReceiver));
                    return;
                };
                skip.store(BYTES_PER_SECOND / 2, Ordering::Relaxed);
                let (tuner, gains) = network_tuner(kind);
                emit(SourceEvent::Ready {
                    tuner: tuner.into(),
                    name: address,
                    gains: gains.to_vec(),
                });
                let mut block = vec![0; 65_536];
                while input.read_exact(&mut block).is_ok() {
                    // The server does not say when a command took effect, so ignore what
                    // was probably still on its way.
                    let left = skip.load(Ordering::Relaxed);
                    if left > 0 {
                        skip.store(left.saturating_sub(block.len()), Ordering::Relaxed);
                        continue;
                    }
                    let hz = tuned.swap(0, Ordering::Relaxed);
                    if hz != 0 {
                        emit(SourceEvent::Tuned(hz));
                    }
                    let changed = gain.lock().ok().and_then(|mut g| g.take());
                    if let Some(g) = changed {
                        emit(SourceEvent::Gain(g));
                    }
                    if backlog.add() && !emit(SourceEvent::Samples(block.clone())) {
                        return;
                    }
                }
                emit(SourceEvent::Failed(Problem::NetworkReceiver));
            })?;
        Ok(Self {
            control: Control::Network {
                link,
                skip,
                tuned,
                gain,
            },
        })
    }

    /// Plays recordings or test signals: a folder with one file per channel (`11D.iq`),
    /// or a single file that stands for channel 5A. Used for development and tests.
    pub fn files(path: PathBuf, fast: bool, backlog: Backlog, emit: Emit) -> io::Result<Self> {
        let stop = Arc::new(AtomicBool::new(false));
        // The frequency to go to next. Taken, so that asking for the same one again also
        // gets an answer, as from a real receiver.
        let hz = Arc::new(AtomicU32::new(0));
        let shared = (stop.clone(), hz.clone());
        emit(SourceEvent::Ready {
            tuner: "Test".into(),
            name: "Test signal".into(),
            gains: Vec::new(),
        });
        thread::Builder::new()
            .name("receiver".into())
            .spawn(move || {
                let (stop, hz) = shared;
                let mut current = 0;
                let mut data = Vec::new();
                let mut position = 0;
                let mut due = Instant::now();
                const BLOCK: usize = 65_536;
                while !stop.load(Ordering::Relaxed) {
                    let wanted = hz.swap(0, Ordering::Relaxed);
                    if wanted != 0 {
                        current = wanted;
                        data = file_for(&path, wanted);
                        position = 0;
                        emit(SourceEvent::Tuned(wanted));
                    }
                    if current == 0 {
                        thread::sleep(Duration::from_millis(5));
                        continue;
                    }
                    let block = (0..BLOCK)
                        .map(|i| data[(position + i) % data.len()])
                        .collect();
                    position = (position + BLOCK) % data.len();
                    if fast {
                        while !backlog.add() && !stop.load(Ordering::Relaxed) {
                            thread::sleep(Duration::from_millis(1));
                        }
                    } else {
                        due += Duration::from_secs_f64(BLOCK as f64 / BYTES_PER_SECOND as f64);
                        thread::sleep(due.saturating_duration_since(Instant::now()));
                        if !backlog.add() {
                            continue;
                        }
                    }
                    if !emit(SourceEvent::Samples(block)) {
                        return;
                    }
                }
            })?;
        Ok(Self {
            control: Control::Files { stop, hz },
        })
    }

    pub fn tune(&mut self, frequency: u32) {
        match &mut self.control {
            Control::Usb { input, .. } => tell(input, &format!("freq {frequency}\n")),
            Control::Network {
                link, skip, tuned, ..
            } => {
                if let Ok(mut link) = link.lock() {
                    link.hz = Some(frequency);
                    link.send(1, frequency);
                }
                tuned.store(frequency, Ordering::Relaxed);
                skip.store(BYTES_PER_SECOND / 2, Ordering::Relaxed);
            }
            Control::Files { hz, .. } => hz.store(frequency, Ordering::Relaxed),
        }
    }

    /// `gain` is in tenths of a dB.
    pub fn set_gain(&mut self, value: i32) {
        match &mut self.control {
            Control::Usb { input, .. } => tell(input, &format!("gain {value}\n")),
            Control::Network {
                link, skip, gain, ..
            } => {
                if let Ok(mut link) = link.lock() {
                    link.gain = Some(value);
                    link.send(4, value as u32);
                }
                if let Ok(mut g) = gain.lock() {
                    *g = Some(value);
                }
                skip.fetch_max(BYTES_PER_SECOND / 4, Ordering::Relaxed);
            }
            Control::Files { .. } => {}
        }
    }
}

impl Drop for Source {
    fn drop(&mut self) {
        match &mut self.control {
            Control::Usb { child, input } => {
                // The helper leaves by itself when its input closes.
                drop(input.take());
                for _ in 0..150 {
                    if !matches!(child.try_wait(), Ok(None)) {
                        return;
                    }
                    thread::sleep(Duration::from_millis(10));
                }
                let _ = child.kill();
                let _ = child.wait();
            }
            Control::Network { link, .. } => {
                if let Ok(mut link) = link.lock() {
                    link.closed = true;
                    if let Some(stream) = &link.stream {
                        let _ = stream.shutdown(Shutdown::Both);
                    }
                }
            }
            Control::Files { stop, .. } => stop.store(true, Ordering::Relaxed),
        }
    }
}

/// Waits until the server says hello, then passes on what has been wished for meanwhile.
/// Returns the connection and the kind of tuner.
fn greet(address: &str, link: &Mutex<Link>) -> io::Result<(TcpStream, u32)> {
    let end = Instant::now() + PATIENCE;
    let gone = || io::Error::from(io::ErrorKind::ConnectionAborted);
    let mut stream = connect(address.to_socket_addrs()?.collect(), end)?;
    stream.set_nodelay(true)?;
    {
        let mut link = link.lock().map_err(|_| gone())?;
        if link.closed {
            return Err(gone());
        }
        link.stream = Some(stream.try_clone()?);
    }
    stream.set_read_timeout(Some(remaining(end)?))?;
    let mut head = [0; 12];
    stream.read_exact(&mut head)?;
    if &head[..4] != b"RTL0" {
        return Err(io::ErrorKind::InvalidData.into());
    }
    stream.set_read_timeout(Some(Duration::from_secs(4)))?;
    let mut link = link.lock().map_err(|_| gone())?;
    link.ready = true;
    link.send(2, SAMPLE_RATE);
    link.send(3, 1);
    if let Some(gain) = link.gain {
        link.send(4, gain as u32);
    }
    if let Some(hz) = link.hz {
        link.send(1, hz);
    }
    let kind = u32::from_be_bytes([head[4], head[5], head[6], head[7]]);
    Ok((stream, kind))
}

fn remaining(end: Instant) -> io::Result<Duration> {
    let left = end.saturating_duration_since(Instant::now());
    (!left.is_zero())
        .then_some(left)
        .ok_or_else(|| io::ErrorKind::TimedOut.into())
}

/// A name such as `raspberrypi.local` often stands for several addresses, but `rtl_tcp`
/// usually answers only on the IPv4 one. So that comes first, then all others.
fn connect(mut addresses: Vec<SocketAddr>, end: Instant) -> io::Result<TcpStream> {
    addresses.sort_by_key(|a| !a.is_ipv4());
    let mut result = Err(io::ErrorKind::NotFound.into());
    for address in addresses {
        result = TcpStream::connect_timeout(&address, remaining(end)?);
        if result.is_ok() {
            break;
        }
    }
    result
}

fn helper_command(helper: &Path) -> Command {
    #[allow(unused_mut)]
    let mut command = Command::new(helper);
    #[cfg(windows)]
    {
        // Do not flash a console window.
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    command
}

fn tell(input: &mut Option<ChildStdin>, line: &str) {
    if let Some(input) = input {
        // A failure shows up as the end of the helper's output.
        let _ = input
            .write_all(line.as_bytes())
            .and_then(|()| input.flush());
    }
}

fn send(mut stream: &TcpStream, command: u8, value: u32) -> io::Result<()> {
    let v = value.to_be_bytes();
    stream.write_all(&[command, v[0], v[1], v[2], v[3]])
}

/// Reads the helper's output. Returns true if it reported a problem.
fn read_frames(mut output: impl Read, backlog: &Backlog, emit: &Emit) -> io::Result<bool> {
    loop {
        let mut head = [0; 5];
        output.read_exact(&mut head)?;
        let len = u32::from_le_bytes([head[1], head[2], head[3], head[4]]);
        let mut data = vec![0; len as usize];
        output.read_exact(&mut data)?;
        if head[0] == 1 {
            if backlog.add() && !emit(SourceEvent::Samples(data)) {
                return Ok(true);
            }
            continue;
        }
        if let Some(event) = parse(&String::from_utf8_lossy(&data)) {
            let failed = matches!(event, SourceEvent::Failed(_));
            emit(event);
            if failed {
                return Ok(true);
            }
        }
    }
}

fn parse(line: &str) -> Option<SourceEvent> {
    let mut parts = line.split('\t');
    Some(match parts.next()? {
        "ready" => SourceEvent::Ready {
            tuner: parts.next()?.to_uppercase(),
            name: parts.next()?.into(),
            gains: parts
                .next()?
                .split(',')
                .filter_map(|g| g.parse().ok())
                .collect(),
        },
        "tuned" => SourceEvent::Tuned(parts.next()?.parse().ok()?),
        "gain" => SourceEvent::Gain(parts.next()?.parse().ok()?),
        "error" => SourceEvent::Failed(match parts.next()? {
            "no-device" => Problem::NoReceiver,
            "busy" => Problem::ReceiverBusy,
            "permission" => Problem::Permission,
            "driver" => Problem::DriverMissing,
            "no-tuner" => Problem::UnknownTuner,
            _ => Problem::ReceiverLost,
        }),
        _ => return None,
    })
}

fn network_tuner(kind: u32) -> (&'static str, &'static [i32]) {
    match kind {
        1 => (
            "E4000",
            &[
                -10, 15, 40, 65, 90, 115, 140, 165, 190, 215, 240, 290, 340, 420,
            ],
        ),
        2 => ("FC0012", &[-99, -40, 71, 179, 192]),
        3 => (
            "FC0013",
            &[
                -99, -73, -65, -63, -60, -58, -54, 58, 61, 63, 65, 67, 68, 70, 71, 179, 181, 182,
                184, 186, 188, 191, 197,
            ],
        ),
        4 => ("FC2580", &[]),
        5 | 6 => (
            if kind == 5 { "R820T" } else { "R828D" },
            &[
                0, 9, 14, 27, 37, 77, 87, 125, 144, 157, 166, 197, 207, 229, 254, 280, 297, 328,
                338, 364, 372, 386, 402, 421, 434, 439, 445, 480, 496,
            ],
        ),
        _ => ("RTL-SDR", &[]),
    }
}

fn file_for(path: &Path, hz: u32) -> Vec<u8> {
    let name = channels::CHANNELS
        .iter()
        .find(|c| c.hz == hz)
        .map_or("", |c| c.name);
    let file = if path.is_dir() {
        Some(path.join(format!("{name}.iq")))
    } else {
        (name == "5A").then(|| path.to_owned())
    };
    file.and_then(|f| std::fs::read(f).ok())
        .filter(|d| d.len() > 1)
        .unwrap_or_else(|| {
            // An empty channel: nothing but noise.
            let mut v = 1u32;
            (0..1 << 20)
                .map(|_| {
                    v ^= v << 13;
                    v ^= v >> 17;
                    v ^= v << 5;
                    124 + (v >> 24 & 7) as u8
                })
                .collect()
        })
}

/// Notices sticks being plugged in and out while none is in use.
pub struct Watcher {
    child: Child,
}

/// A connected stick: serial number and name.
pub type Device = (String, String);

impl Watcher {
    pub fn start(helper: &Path, found: impl Fn(Vec<Device>) + Send + 'static) -> io::Result<Self> {
        let mut child = helper_command(helper)
            .arg("watch")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        let output = child.stdout.take().ok_or(io::ErrorKind::BrokenPipe)?;
        thread::Builder::new()
            .name("watcher".into())
            .spawn(move || {
                for line in BufReader::new(output).lines().map_while(Result::ok) {
                    let devices = line.split('\x1e').filter_map(|d| {
                        let mut parts = d.split('\t');
                        Some((parts.next()?.to_owned(), parts.next()?.to_owned()))
                    });
                    found(devices.collect());
                }
            })?;
        Ok(Self { child })
    }
}

impl Drop for Watcher {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_address_that_answers() {
        let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let right = server.local_addr().unwrap();
        let closed = |ip: &str| SocketAddr::new(ip.parse().unwrap(), 1);
        let end = Instant::now() + PATIENCE;
        let stream = connect(vec![closed("::1"), closed("127.0.0.1"), right], end).unwrap();
        assert_eq!(stream.peer_addr().unwrap(), right);
        assert!(connect(vec![closed("::1")], end).is_err());
        assert!(connect(Vec::new(), end).is_err());
    }

    #[test]
    fn understands_the_helper() {
        let mut stream = Vec::new();
        let mut frame = |kind: u8, data: &[u8]| {
            stream.push(kind);
            stream.extend((data.len() as u32).to_le_bytes());
            stream.extend(data);
        };
        frame(2, b"ready\tFc0012\tRealtek Stick\t-99,-40,71");
        frame(2, b"tuned\t222064000");
        frame(1, &[127, 128]);
        frame(2, b"gain\tauto");
        frame(2, b"error\tbusy\tin use");
        let seen = Arc::new(Mutex::new(Vec::new()));
        let events = seen.clone();
        let emit: Emit = Arc::new(move |e| {
            events.lock().unwrap().push(e);
            true
        });
        assert!(read_frames(&stream[..], &Backlog::default(), &emit).unwrap());
        assert_eq!(
            *seen.lock().unwrap(),
            [
                SourceEvent::Ready {
                    tuner: "FC0012".into(),
                    name: "Realtek Stick".into(),
                    gains: vec![-99, -40, 71]
                },
                SourceEvent::Tuned(222_064_000),
                SourceEvent::Samples(vec![127, 128]),
                SourceEvent::Failed(Problem::ReceiverBusy),
            ]
        );
    }
}
