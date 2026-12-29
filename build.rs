fn main() {
    println!("cargo:rerun-if-changed=assets/swell.ico");
    println!("cargo:rerun-if-changed=assets/swell.manifest");
    // Where updates come from, and the key they must be signed with. Only tests change them.
    let here = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let from = "https://github.com/Redwan002117/swell/releases".to_string();
    for (name, usual) in [("SWELL_FROM", from), ("SWELL_KEY", format!("{here}/assets/update.key"))] {
        println!("cargo:rerun-if-env-changed={name}");
        println!("cargo:rustc-env={name}={}", std::env::var(name).unwrap_or(usual));
    }
    let mut about = winresource::WindowsResource::new();
    about
        .set_icon("assets/swell.ico")
        .set_manifest_file("assets/swell.manifest")
        .set("FileDescription", "Swell")
        .set("ProductName", "Swell")
        .set("CompanyName", "Bohuvuj");
    if let Err(error) = about.compile() {
        println!("cargo:warning=no icon in the program: {error}");
    }
}
