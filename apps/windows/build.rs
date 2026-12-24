fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    // Puts the Windows App Runtime beside the program.
    windows_reactor_setup::as_self_contained();
    // The resource compiler only runs on Windows. Development builds elsewhere have no icon.
    if cfg!(windows) {
        let icon = "../../packaging/icons/DABoxide.ico";
        println!("cargo:rerun-if-changed={icon}");
        winresource::WindowsResource::new()
            .set_icon(icon)
            .set("ProductName", "DABoxide")
            .set("FileDescription", "DABoxide")
            .set("LegalCopyright", "© 2026 Pedram Azimaei")
            .compile()
            .expect("the program's icon and version can be added");
    }
}
