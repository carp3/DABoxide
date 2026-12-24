//! The only program that people see in the portable version. Windows needs dozens of files
//! right beside the real one, so that is one folder further down.
#![cfg_attr(windows, windows_subsystem = "windows")]

use std::process::Command;

fn main() -> std::io::Result<()> {
    let here = std::env::current_exe()?;
    let folder = here.with_file_name("DABoxide");
    Command::new(folder.join("DABoxide.exe"))
        .args(std::env::args_os().skip(1))
        .current_dir(folder)
        .spawn()?;
    Ok(())
}
