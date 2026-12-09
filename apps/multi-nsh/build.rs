//! Embeds the app icon in the Windows executable, so the taskbar, Alt+Tab and
//! the title bar show it instead of the default application icon. nsh uses the
//! executable's own icon when it has one (`has_own_icon`), and only falls back
//! to `AppOptions::icon` otherwise.

use std::{env, fs, path::PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=resources/app.ico");
    println!("cargo:rerun-if-changed=build.rs");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("manifest dir"));
    let icon = root.join("resources/app.ico");
    if !icon.is_file() {
        return;
    }
    let quote = |text: &str| text.replace('\\', "\\\\").replace('"', "\\\"");
    let resource = format!(
        "#pragma code_page(65001)\n#include <windows.h>\n1 ICON \"{}\"\n",
        quote(&icon.display().to_string()),
    );
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("out dir"));
    let rc = out.join("app.rc");
    fs::write(&rc, resource).expect("write app.rc");
    let _ = embed_resource::compile_for(&rc, ["github-fork-sync-nsh"], embed_resource::NONE);
}
