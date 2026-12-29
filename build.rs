fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    println!("cargo:rerun-if-changed=assets/app.manifest");

    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon.ico");
        res.set_manifest_file("assets/app.manifest");
        res.set("ProductName", "ControllerToMouse");
        res.set(
            "FileDescription",
            "Turns any Windows game controller into a mouse and desktop remote",
        );
        res.set("LegalCopyright", "Copyright (c) 2026 Berke Kuruoglu (MIT)");
        if let Err(err) = res.compile() {
            panic!("failed to compile Windows resources: {err}");
        }
    }
}
