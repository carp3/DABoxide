//! DABoxide for Linux, with GTK 4 and libadwaita.

#[cfg(target_os = "linux")]
mod access;
#[cfg(target_os = "linux")]
mod app;
#[cfg(target_os = "linux")]
mod list;
#[cfg(target_os = "linux")]
mod media;
#[cfg(target_os = "linux")]
mod pictures;
#[cfg(target_os = "linux")]
mod settings;
#[cfg(target_os = "linux")]
mod tile;
#[cfg(target_os = "linux")]
mod window;

#[cfg(target_os = "linux")]
fn main() -> gtk::glib::ExitCode {
    app::run()
}

#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!("This app is for Linux.");
}
