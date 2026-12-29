fn main() {
    println!("cargo:rerun-if-changed=assets/swell.ico");
    let mut about = winresource::WindowsResource::new();
    about.set_icon("assets/swell.ico").set("FileDescription", "Swell").set("ProductName", "Swell");
    if let Err(error) = about.compile() {
        println!("cargo:warning=no icon in the program: {error}");
    }
}
