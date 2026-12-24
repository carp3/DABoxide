//! Programme associated data: text and images sent along with the audio (EN 300 401, 7.4).

use crate::mot::{MotAssembler, MotObject};
use crate::{charset, crc};

/// The text a station is currently showing.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DynamicLabel {
    pub text: String,
    /// Song title and artist, when the station marks them with DL Plus.
    pub title: Option<String>,
    pub artist: Option<String>,
}

pub enum PadEvent {
    Label(DynamicLabel),
    Image(MotObject),
    /// Part of the station information, such as a logo.
    Information(MotObject),
}

/// Data types of X-PAD content.
const LENGTH: u8 = 1;
const LABEL_START: u8 = 2;
const LABEL_MORE: u8 = 3;

pub struct PadDecoder {
    slideshow: Files,
    information: Option<Files>,
    /// Length announced for the next data group.
    group_len: Option<usize>,
    /// Type and length of the last content, for frames that do not repeat them.
    last: Option<(u8, usize)>,
    label: LabelDecoder,
}

/// Files sent under one X-PAD application type.
struct Files {
    kind: u8,
    group: Vec<u8>,
    len: Option<usize>,
    objects: MotAssembler,
}

impl Files {
    fn new(kind: u8) -> Self {
        Self {
            kind,
            group: Vec::new(),
            len: None,
            objects: MotAssembler::new(),
        }
    }

    /// Adds content of this type, which starts a data group or continues one.
    fn feed(&mut self, start: Option<Option<usize>>, part: &[u8]) -> Vec<MotObject> {
        if let Some(len) = start {
            self.group.clear();
            self.len = len;
        }
        self.group.extend_from_slice(part);
        let Some(len) = self.len.filter(|&l| l > 0 && self.group.len() >= l) else {
            return Vec::new();
        };
        self.len = None;
        let mut done = self
            .objects
            .group(&self.group[..len])
            .into_iter()
            .collect::<Vec<_>>();
        done.extend(self.objects.take_listed());
        done
    }
}

impl PadDecoder {
    /// Takes the X-PAD application types that carry the slideshow, normally 12, and
    /// station information, if any.
    pub fn new(slideshow: u8, information: Option<u8>) -> Self {
        Self {
            slideshow: Files::new(slideshow),
            information: information.map(Files::new),
            group_len: None,
            last: None,
            label: LabelDecoder::default(),
        }
    }

    pub fn configure(&mut self, slideshow: u8, information: Option<u8>) {
        if self.slideshow.kind != slideshow {
            self.slideshow = Files::new(slideshow);
        }
        if self.information.as_ref().map(|f| f.kind) != information {
            self.information = information.map(Files::new);
        }
    }

    /// Finds the PAD in an AAC unit, where it is the first element.
    pub fn feed_aac(&mut self, unit: &[u8], events: &mut Vec<PadEvent>) {
        // A data stream element starts with the bits 100.
        if unit.len() < 3 || unit[0] >> 5 != 4 {
            return;
        }
        let (mut from, mut len) = (2, usize::from(unit[1]));
        if len == 255 {
            len += usize::from(unit[2]);
            from = 3;
        }
        if let Some(pad) = unit.get(from..from + len) {
            self.feed(pad, events);
        }
    }

    /// Finds the PAD at the end of an MPEG layer II frame.
    pub fn feed_mp2(&mut self, frame: &[u8], bitrate: u16, mono: bool, events: &mut Vec<PadEvent>) {
        let checksum = if bitrate >= if mono { 56 } else { 112 } {
            4
        } else {
            2
        };
        let Some((body, fixed)) = frame.split_last_chunk::<2>() else {
            return;
        };
        let end = body.len().saturating_sub(checksum);
        // At most 196 bytes of extended data fit in a frame.
        let mut pad = body[end.saturating_sub(196)..end].to_vec();
        pad.extend(fixed);
        self.feed(&pad, events);
    }

    fn feed(&mut self, pad: &[u8], events: &mut Vec<PadEvent>) {
        let Some((extended, &[info, flags])) = pad.split_last_chunk::<2>() else {
            return;
        };
        if info >> 6 != 0 {
            return;
        }
        // Extended data is sent last byte first.
        let mut data = extended.iter().rev().copied();
        let listed = flags & 2 != 0;
        let mut contents: Vec<(u8, usize)> = Vec::new();
        match (info >> 4 & 3, listed) {
            (1, true) => contents.extend(data.next().map(|c| (c & 31, 3))),
            (1, false) => contents.extend(self.last.map(|(kind, _)| (kind, 4))),
            (2, true) => {
                for _ in 0..4 {
                    let Some(c) = data.next().filter(|c| c & 31 != 0) else {
                        break;
                    };
                    let len = [4, 6, 8, 12, 16, 24, 32, 48][usize::from(c >> 5)];
                    contents.push((c & 31, len));
                }
            }
            (2, false) => contents.extend(self.last),
            _ => return,
        }
        for &(kind, len) in &contents {
            let part: Vec<u8> = data.by_ref().take(len).collect();
            if part.len() < len {
                self.last = None;
                return;
            }
            self.content(kind, &part, events);
        }
        self.last = contents.last().map(|&(kind, len)| {
            let more = kind == LABEL_START
                || kind == self.slideshow.kind
                || self.information.as_ref().is_some_and(|f| f.kind == kind);
            // With several contents, a continued frame is filled by the last one alone.
            (
                kind + u8::from(more),
                if contents.len() == 1 {
                    len
                } else {
                    total(&contents)
                },
            )
        });
    }

    fn content(&mut self, kind: u8, part: &[u8], events: &mut Vec<PadEvent>) {
        match kind {
            LENGTH => {
                self.group_len = (part.len() >= 4 && crc::check(&part[..4]))
                    .then(|| usize::from(part[0] & 0x3F) << 8 | usize::from(part[1]));
            }
            LABEL_START | LABEL_MORE => {
                if let Some(label) = self.label.feed(kind == LABEL_START, part) {
                    events.push(PadEvent::Label(label));
                }
            }
            _ => {
                let files = [Some(&mut self.slideshow), self.information.as_mut()];
                for (n, files) in files.into_iter().enumerate() {
                    let Some(files) = files.filter(|f| kind == f.kind || kind == f.kind + 1) else {
                        continue;
                    };
                    let start = (kind == files.kind).then(|| self.group_len.take());
                    let done = files.feed(start, part).into_iter();
                    if n == 0 {
                        events.extend(done.map(PadEvent::Image));
                    } else {
                        events.extend(done.map(PadEvent::Information));
                    }
                }
            }
        }
    }
}

/// Room in a continued frame: all contents plus the list that is no longer sent.
fn total(contents: &[(u8, usize)]) -> usize {
    let list = contents.len() + usize::from(contents.len() < 4);
    contents.iter().map(|c| c.1).sum::<usize>() + list
}

#[derive(Default)]
struct LabelDecoder {
    group: Vec<u8>,
    segments: Vec<Option<Vec<u8>>>,
    count: Option<usize>,
    toggle: Option<bool>,
    charset: u8,
    text: Option<(bool, String)>,
    /// Marked parts of the text: (toggle, song playing, [(type, start, length)]).
    tags: Option<(bool, bool, Vec<Tag>)>,
    shown: DynamicLabel,
}

type Tag = (u8, usize, usize);

impl LabelDecoder {
    fn feed(&mut self, start: bool, part: &[u8]) -> Option<DynamicLabel> {
        if start {
            self.group.clear();
        } else if self.group.is_empty() {
            return None;
        }
        self.group.extend_from_slice(part);
        let &[a, b, ..] = &self.group[..] else {
            return None;
        };
        let command = a & 0x10 != 0;
        let len = match (command, a & 15) {
            (true, 1) => 0,
            (true, 2) => usize::from(b & 15) + 1,
            (true, _) => {
                self.group.clear();
                return None;
            }
            (false, n) => usize::from(n) + 1,
        };
        if self.group.len() < len + 4 {
            return None;
        }
        let group = std::mem::take(&mut self.group);
        if !crc::check(&group[..len + 4]) {
            return None;
        }
        let body = &group[2..2 + len];
        let toggle = a & 0x80 != 0;
        if !command {
            self.segment(a, b, toggle, body);
        } else if len == 0 {
            self.text = Some((toggle, String::new()));
        } else {
            self.plus(b & 0x80 != 0, body);
        }
        let label = self.current()?;
        (label != self.shown).then(|| {
            self.shown = label.clone();
            label
        })
    }

    fn segment(&mut self, a: u8, b: u8, toggle: bool, body: &[u8]) {
        let (first, last) = (a & 0x40 != 0, a & 0x20 != 0);
        if self.toggle != Some(toggle) {
            self.toggle = Some(toggle);
            self.segments = vec![None; 8];
            self.count = None;
        }
        let index = if first {
            self.charset = b >> 4;
            0
        } else {
            usize::from(b >> 4 & 7)
        };
        if last {
            self.count = Some(index + 1);
        }
        self.segments[index] = Some(body.to_vec());
        if let Some(n) = self.count {
            let parts: Option<Vec<_>> = self.segments[..n].iter().cloned().collect();
            if let Some(parts) = parts {
                let text = charset::decode(&parts.concat(), self.charset);
                self.text = Some((toggle, text));
            }
        }
    }

    /// Reads which parts of the text are the title and artist (TS 102 980).
    fn plus(&mut self, toggle: bool, body: &[u8]) {
        if body[0] >> 4 != 0 {
            return;
        }
        let count = usize::from(body[0] & 3) + 1;
        let tags = body[1..]
            .chunks_exact(3)
            .take(count)
            .map(|t| {
                (
                    t[0] & 127,
                    usize::from(t[1] & 127),
                    usize::from(t[2] & 127) + 1,
                )
            })
            .collect();
        self.tags = Some((toggle, body[0] & 4 != 0, tags));
    }

    fn current(&self) -> Option<DynamicLabel> {
        const TITLE: u8 = 1;
        const ARTIST: u8 = 4;
        let (toggle, text) = self.text.as_ref()?;
        let find = |kind: u8| {
            let (_, running, tags) = self.tags.as_ref().filter(|t| t.0 == *toggle)?;
            let &(_, start, len) = tags.iter().find(|t| t.0 == kind).filter(|_| *running)?;
            let part: String = text.chars().skip(start).take(len).collect();
            Some(charset::tidy(&part)).filter(|p| !p.is_empty())
        };
        Some(DynamicLabel {
            text: charset::tidy(text),
            title: find(TITLE),
            artist: find(ARTIST),
        })
    }
}
