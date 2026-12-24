fn main() {
    // The resource compiler only runs on Windows.
    if cfg!(windows) && std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let icon = "../../../packaging/icons/DABoxide.ico";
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
