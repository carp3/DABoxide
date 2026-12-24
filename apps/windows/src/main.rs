//! DABoxide for Windows, with WinUI 3.
#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(windows)]
mod app;
#[cfg(windows)]
mod identity;
#[cfg(windows)]
mod main_view;
#[cfg(windows)]
mod media;
#[cfg(windows)]
mod pictures;
#[cfg(windows)]
mod settings;
#[cfg(windows)]
mod stations;
#[cfg(windows)]
mod style;
#[cfg(windows)]
mod system;

fn main() {
    #[cfg(windows)]
    app::run();
    #[cfg(not(windows))]
    eprintln!("This is the Windows app.");
}
