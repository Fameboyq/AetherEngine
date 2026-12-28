fn main() {
    if std::env::var_os("CARGO_CFG_WINDOWS").is_some() {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon.ico");
        res.set("ProductName", "AetherEngine");
        res.set("FileDescription", "AetherEngine — Live Wallpaper Studio");
        res.set("OriginalFilename", "AetherEngine.exe");
        res.set("CompanyName", "Fameboyq");
        if let Err(e) = res.compile() {
            println!("cargo:warning=winresource compile skipped: {e}");
        }
    }
    println!("cargo:rerun-if-changed=assets/icon.ico");
}
