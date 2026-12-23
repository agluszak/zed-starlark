use std::fs;
use std::path::Path;
use zed_extension_api::{self as zed, Architecture, Os, Result};

const VERSION: &str = "v0.1.23";
const RELEASES: &str = "https://github.com/agluszak/starpls/releases/download";

fn asset(os: Os, arch: Architecture) -> Result<&'static str> {
    match (os, arch) {
        (Os::Linux, Architecture::X8664) => Ok("starpls-linux-amd64"),
        (Os::Linux, Architecture::Aarch64) => Ok("starpls-linux-aarch64"),
        _ => Err(format!(
            "Starpls {VERSION} has no build for {os:?} {arch:?}. Set lsp.starpls.binary.path in Zed settings."
        )),
    }
}

pub fn binary_path(server: &zed::LanguageServerId) -> Result<String> {
    let (os, arch) = zed::current_platform();
    let asset = asset(os, arch)?;
    let dir = format!("agluszak-{asset}-{VERSION}");
    let binary = format!("{dir}/starpls");
    if Path::new(&binary).is_file() {
        return Ok(binary);
    }

    zed::set_language_server_installation_status(
        server,
        &zed::LanguageServerInstallationStatus::Downloading,
    );
    // Only expose a complete, executable file to subsequent launches.
    let staging = format!("{dir}/download");
    fs::create_dir_all(&staging).map_err(|e| format!("Cannot create {staging}: {e}"))?;
    let url = format!("{RELEASES}/{VERSION}/{asset}.tar.gz");
    zed::download_file(&url, &staging, zed::DownloadedFileType::GzipTar)
        .map_err(|e| format!("Failed to download {url}: {e}"))?;
    let downloaded = format!("{staging}/starpls");
    zed::make_file_executable(&downloaded)?;
    fs::rename(downloaded, &binary).map_err(|e| format!("Cannot install {binary}: {e}"))?;
    Ok(binary)
}

#[test]
fn managed_assets_match_the_linux_release() {
    assert_eq!(
        asset(Os::Linux, Architecture::X8664).unwrap(),
        "starpls-linux-amd64"
    );
    assert_eq!(
        asset(Os::Linux, Architecture::Aarch64).unwrap(),
        "starpls-linux-aarch64"
    );
    for os in [Os::Mac, Os::Windows] {
        assert!(
            asset(os, Architecture::X8664)
                .unwrap_err()
                .contains("binary.path")
        );
    }
    assert!(asset(Os::Linux, Architecture::X86).is_err());
}
