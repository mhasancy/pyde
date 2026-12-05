//! On Windows, puts the app icon and the version details into the program
//! file. GPUI shows icon resource 1 on the window, the taskbar and Alt+Tab;
//! Explorer and Task Manager read the name and version from the details.
//!
//! The resource script is written here rather than kept in the repository so
//! the version always matches `Cargo.toml`.

use std::path::PathBuf;
use std::{env, fs};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=resources/pyde.ico");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let icon = manifest_dir.join("resources").join("pyde.ico");
    let version = env::var("CARGO_PKG_VERSION").unwrap();
    let numbers: Vec<u16> = version
        .split(['.', '-', '+'])
        .take(3)
        .map(|part| part.parse().unwrap_or(0))
        .collect();
    let [major, minor, patch] = [0, 1, 2].map(|i| numbers.get(i).copied().unwrap_or(0));

    let script = format!(
        r#"1 ICON "{icon}"

1 VERSIONINFO
FILEVERSION {major},{minor},{patch},0
PRODUCTVERSION {major},{minor},{patch},0
FILEOS 0x40004
FILETYPE 0x1
BEGIN
    BLOCK "StringFileInfo"
    BEGIN
        BLOCK "040904B0"
        BEGIN
            VALUE "FileDescription", "PyDE"
            VALUE "FileVersion", "{version}"
            VALUE "InternalName", "pyde-app"
            VALUE "OriginalFilename", "pyde-app.exe"
            VALUE "ProductName", "PyDE"
            VALUE "ProductVersion", "{version}"
        END
    END
    BLOCK "VarFileInfo"
    BEGIN
        VALUE "Translation", 0x409, 1200
    END
END
"#,
        icon = icon.display().to_string().replace('\\', "\\\\"),
    );
    let out = PathBuf::from(env::var("OUT_DIR").unwrap()).join("pyde.rc");
    fs::write(&out, script).unwrap();
    // A program without its icon is not worth shipping, so a missing resource
    // compiler stops the build rather than leaving the icon out.
    embed_resource::compile(&out, embed_resource::NONE)
        .manifest_required()
        .unwrap();
}
