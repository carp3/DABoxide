//! Presents the radio in web browsers.
//!
//! [`follow`] runs the server according to the listener's settings. [`Server::start`]
//! runs it unconditionally.

mod guard;
mod routes;
mod sound;

use daboxide_core::{Command, Engine, WebPreferences, WebStatus};
use std::io::ErrorKind;
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener, UdpSocket};
use std::sync::mpsc::channel;
use std::thread;

/// How to reach the server and who may use it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub address: SocketAddr,
    /// Empty for none.
    pub password: String,
    /// Additional host name, for use behind a proxy.
    pub host: Option<String>,
}

impl From<&WebPreferences> for Config {
    fn from(p: &WebPreferences) -> Self {
        let ip = if p.network {
            Ipv4Addr::UNSPECIFIED
        } else {
            Ipv4Addr::LOCALHOST
        };
        Self {
            address: (ip, p.port).into(),
            password: p.password.clone(),
            host: None,
        }
    }
}

/// A running web server. Dropping it ends all connections.
pub struct Server {
    runtime: Option<tokio::runtime::Runtime>,
    address: SocketAddr,
}

impl Server {
    /// # Errors
    /// If the address cannot be used, for example because the port is taken.
    pub fn start(engine: &Engine, config: &Config) -> std::io::Result<Self> {
        let listener = TcpListener::bind(config.address)?;
        listener.set_nonblocking(true)?;
        let address = listener.local_addr()?;
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(1)
            .thread_name("web")
            .enable_all()
            .build()?;
        let app = routes::router(engine, config);
        runtime.spawn(async move {
            if let Ok(listener) = tokio::net::TcpListener::from_std(listener) {
                let _ = axum::serve(listener, app).await;
            }
        });
        Ok(Self {
            runtime: Some(runtime),
            address,
        })
    }

    /// The address to type into a browser.
    #[must_use]
    pub fn url(&self) -> String {
        let ip = match self.address.ip() {
            ip if ip.is_unspecified() => own_address().unwrap_or(Ipv4Addr::LOCALHOST.into()),
            ip => ip,
        };
        format!("http://{}", SocketAddr::new(ip, self.address.port()))
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        if let Some(runtime) = self.runtime.take() {
            runtime.shutdown_background();
        }
    }
}

/// This computer's address in its network. Connecting a UDP socket sends nothing, it
/// only makes the system choose a route.
fn own_address() -> Option<IpAddr> {
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok()?;
    socket.connect((Ipv4Addr::new(192, 0, 2, 1), 9)).ok()?;
    Some(socket.local_addr().ok()?.ip()).filter(|ip| !ip.is_unspecified())
}

/// Starts and stops the server as the settings say, for as long as the engine lives.
pub fn follow(engine: &Engine) {
    let (sender, changes) = channel();
    let _ = sender.send(());
    engine.on_change(move || {
        let _ = sender.send(());
    });
    let engine = engine.downgrade();
    let _ = thread::Builder::new()
        .name("web-settings".into())
        .spawn(move || {
            let mut current: Option<WebPreferences> = None;
            let mut server = None;
            while changes.recv().is_ok() {
                while changes.try_recv().is_ok() {}
                let Some(engine) = engine() else { return };
                let wanted = engine.state().preferences.web.clone();
                if current.as_ref() == Some(&wanted) {
                    continue;
                }
                // Free the port before using it again.
                drop(server.take());
                let status = if wanted.enabled {
                    match start(&engine, &(&wanted).into()) {
                        Ok(new) => {
                            let url = new.url();
                            server = Some(new);
                            WebStatus::Running(url)
                        }
                        Err(e) => match e.kind() {
                            ErrorKind::AddrInUse => WebStatus::PortBusy(wanted.port),
                            ErrorKind::PermissionDenied => WebStatus::PortReserved(wanted.port),
                            _ => WebStatus::Failed,
                        },
                    }
                } else {
                    WebStatus::Off
                };
                current = Some(wanted);
                engine.send(Command::WebStatus(status));
            }
        });
}

/// Tries for a moment, because a server that was just stopped may still hold the port.
fn start(engine: &Engine, config: &Config) -> std::io::Result<Server> {
    for _ in 0..10 {
        match Server::start(engine, config) {
            Err(e) if e.kind() == ErrorKind::AddrInUse => {
                thread::sleep(std::time::Duration::from_millis(50));
            }
            result => return result,
        }
    }
    Server::start(engine, config)
}
