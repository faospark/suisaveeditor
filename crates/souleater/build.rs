fn main() {
    #[cfg(windows)]
    {
        println!("cargo:rerun-if-changed=../../assets/icon.ico");
        let mut res = winresource::WindowsResource::new();
        res.set_icon("../../assets/icon.ico");
        res.set("ProductName", "Soul Eater Save Editor");
        res.set("FileDescription", "Soul Eater Save Editor — Suikoden I HD Remaster");
        res.set("OriginalFilename", "SoulEater.exe");
        res.compile().expect("Failed to compile Windows icon resource");
    }
}
