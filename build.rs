use std::fs;
use toml_edit::{DocumentMut, value};

fn main() -> std::io::Result<()> {
    println!("cargo:rerun-if-changed=extension.toml");
    let path = "extension.toml";
    let mut manifest = fs::read_to_string(path)?
        .parse::<DocumentMut>()
        .expect("invalid extension.toml");
    let version = env!("CARGO_PKG_VERSION");
    if manifest["version"].as_str() != Some(version) {
        manifest["version"] = value(version);
        fs::write(path, manifest.to_string())?;
    }
    Ok(())
}
