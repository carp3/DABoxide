//! The radio engine behind every DABoxide interface.
//!
//! [`Engine::start`] runs the radio on its own thread. Interfaces send it [`Command`]s
//! and show the [`State`] it publishes. They hold no radio logic of their own.

mod audio;
mod engine;
mod gain;
mod leveller;
mod output;
mod paths;
mod pictures;
mod resample;
mod scan;
mod source;
mod state;
mod store;

pub use engine::{Command, Engine, Options};
pub use output::{CHANNELS, RATE};
pub use paths::Paths;
pub use pictures::PictureSource;
pub use state::{
    Appearance, Codec, Image, Phase, Preferences, Problem, Quality, Receiver, ReceiverChoice,
    ScanProgress, Signal, State, StationInfo, Tile, WebPreferences, WebStatus,
};
