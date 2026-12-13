//! Compiles translations and embeds the icon and version information in
//! Windows executables.

fn main() {
    println!("cargo:rerun-if-changed=product.env");
    let product: std::collections::HashMap<_, _> = include_str!("product.env")
        .lines()
        .filter(|line| !line.starts_with('#') && !line.is_empty())
        .map(|line| {
            let (key, quoted) = line.split_once('=').expect("expected a product assignment");
            let value = quoted
                .strip_prefix('\'')
                .and_then(|value| value.strip_suffix('\''))
                .expect("product values must be single-quoted");
            (key, value)
        })
        .collect();
    for (key, value) in &product {
        println!("cargo:rustc-env={key}={value}");
    }
    fastframe_i18n::build::compile_catalogs("assets/i18n");

    #[cfg(windows)]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        println!("cargo:rerun-if-changed=packaging/windows/zapfast.ico");
        let mut resource = winresource::WindowsResource::new();
        resource
            .set_icon("packaging/windows/zapfast.ico")
            .set("ProductName", product["EVCHAT_NAME"])
            .set("FileDescription", product["EVCHAT_NAME"]);
        if let Err(error) = resource.compile() {
            println!("cargo:warning=Windows resources not embedded: {error}");
        }
    }
}
