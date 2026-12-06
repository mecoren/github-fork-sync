#[path = "build-support/windows-runtime.rs"]
mod windows_runtime;

use std::{env, fs, path::PathBuf};

fn main() {
    windows_runtime::configure();
    println!("cargo:rerun-if-changed=resources/app.ico");
    println!("cargo:rerun-if-changed=build.rs");

    // .slint 在构建期编译进二进制；slint-build 会为每个读取到的文件登记 rerun-if-changed。
    // 显式钉住语言 edition，避免随 Slint 升级发生语义漂移。
    let config = slint_build::CompilerConfiguration::new().with_edition((1, 19));
    slint_build::compile_with_config("ui/app.slint", config).expect("compile ui/app.slint");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("manifest dir"));
    let icon = root.join("resources/app.ico");
    if !icon.is_file() {
        return;
    }
    let version = env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "0.1.0".into());
    let numeric = format!(
        "{},0",
        version
            .split(['-', '+'])
            .next()
            .unwrap_or("0.1.0")
            .replace('.', ",")
    );
    let quote = |text: &str| text.replace('\\', "\\\\").replace('"', "\\\"");
    let resource = format!(
        "#pragma code_page(65001)\n#include <windows.h>\n1 ICON \"{}\"\n1 VERSIONINFO\nFILEVERSION {numeric}\nPRODUCTVERSION {numeric}\nFILEOS VOS_NT_WINDOWS32\nFILETYPE VFT_APP\nBEGIN\n BLOCK \"StringFileInfo\"\n BEGIN\n BLOCK \"040904B0\"\n BEGIN\n VALUE \"ProductName\", \"GitHub Fork Sync\\0\"\n VALUE \"FileDescription\", \"GitHub Fork Sync\\0\"\n VALUE \"FileVersion\", \"{version}\\0\"\n VALUE \"ProductVersion\", \"{version}\\0\"\n VALUE \"CompanyName\", \"github-fork-sync\\0\"\n VALUE \"LegalCopyright\", \"MIT\\0\"\n END\n END\n BLOCK \"VarFileInfo\"\n BEGIN\n VALUE \"Translation\", 0x409, 1200\n END\nEND\n",
        quote(&icon.display().to_string()),
    );
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("out dir"));
    let rc = out.join("app.rc");
    fs::write(&rc, resource).expect("write app.rc");
    let _ = embed_resource::compile_for(&rc, ["github-fork-sync-slint"], embed_resource::NONE);
}
