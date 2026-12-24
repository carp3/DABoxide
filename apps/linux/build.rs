fn main() {
    #[cfg(target_os = "linux")]
    glib_build_tools::compile_resources(
        &["resources"],
        "resources/resources.gresource.xml",
        "daboxide.gresource",
    );
}
