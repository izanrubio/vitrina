fn main() {
    println!("cargo:rerun-if-changed=icons/icon.ico");
    println!("cargo:rerun-if-env-changed=VITRINA_TEST");
    winresource::WindowsResource::new()
        .set_icon("icons/icon.ico")
        .set("ProductName", "Vitrina")
        .set("FileDescription", "Vitrina")
        .compile()
        .expect("The icon could not be added");
}
