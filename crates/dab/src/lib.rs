//! A DAB and DAB+ decoder.
//!
//! Feed raw 8-bit I/Q samples at 2.048 MS/s into a [`Decoder`] and it returns
//! [`Event`]s: the station list, compressed audio frames, scrolling text, slideshow
//! images and station logos. It does no input or output of its own.
//!
//! References in the code are to ETSI EN 300 401 (the DAB system), TS 102 563 (DAB+),
//! TS 101 499 (slideshow), EN 301 234 (MOT), TS 102 980 (DL Plus) and TS 102 371 (SPI).

pub mod channels;
pub mod charset;
pub mod crc;
mod decoder;
mod ensemble;
mod fic;
mod mot;
mod msc;
mod ofdm;
mod packet;
mod pad;
pub mod protection;
pub mod rs;
mod spi;
mod superframe;
pub mod tables;
pub mod viterbi;

pub use decoder::{AudioFrame, Decoder, Event, Signal};
pub use ensemble::{AudioKind, Component, Ensemble, ProgrammeType, Service, SubChannel};
pub use mot::{ImageKind, MotObject};
pub use ofdm::{Demodulator, Frame};
pub use pad::DynamicLabel;
pub use protection::Protection;
pub use superframe::AacFormat;

/// Samples per second expected by the decoder.
pub const SAMPLE_RATE: u32 = 2_048_000;
