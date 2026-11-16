fn main() {
    println!("cargo:rerun-if-changed=assets/speedypad.ico");
    println!("cargo:rerun-if-changed=assets/app.manifest");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/speedypad.ico")
            .set_manifest_file("assets/app.manifest")
            .set("FileDescription", "SpeedyPad")
            .set("ProductName", "SpeedyPad")
            .set("CompanyName", "SpeedyPad")
            .set("LegalCopyright", "SpeedyPad");
        if let Err(e) = res.compile() {
            println!("cargo:warning=Ressourcen konnten nicht eingebettet werden: {e}");
        }
    }
}
