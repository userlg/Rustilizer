fn main() {
    #[cfg(windows)]
    {
        let mut res = winres::WindowsResource::new();
        res.set_icon("assets/icon.ico");
        res.set("ProductName", "Rustilizer");
        res.set(
            "FileDescription",
            "Rustilizer - Next-Gen Desktop Audio Visualizer",
        );
        res.set("LegalCopyright", "Copyright (C) 2026");
        if let Err(e) = res.compile() {
            // A release without its icon must not pass as a good build.
            if std::env::var("PROFILE").as_deref() == Ok("release") {
                panic!("Failed to compile Windows resource: {e}");
            }
            eprintln!("Warning: Failed to compile Windows resource: {e}");
        }
    }
}
