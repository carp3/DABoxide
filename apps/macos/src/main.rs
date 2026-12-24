//! DABoxide for macOS, built with AppKit.

#[cfg(target_os = "macos")]
mod app;
#[cfg(target_os = "macos")]
mod kit;
#[cfg(target_os = "macos")]
mod list;
#[cfg(target_os = "macos")]
mod media;
#[cfg(target_os = "macos")]
mod menus;
#[cfg(target_os = "macos")]
mod pictures;
#[cfg(target_os = "macos")]
mod settings;
#[cfg(target_os = "macos")]
mod tile;
#[cfg(all(target_os = "macos", feature = "tour"))]
mod tour;
#[cfg(target_os = "macos")]
mod window;

fn main() {
    #[cfg(target_os = "macos")]
    app::run();
    #[cfg(not(target_os = "macos"))]
    eprintln!("This is the macOS app.");
}
