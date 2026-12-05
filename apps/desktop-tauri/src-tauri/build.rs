// 测试用声明：未构建前端时也要能通过 workspace 级的 cargo check/test。
// 正式构建前必须运行 pnpm build（README 已注明），否则产物会嵌入空资源。
#[path = "build-support/windows-runtime.rs"]
mod windows_runtime;

use std::{env, fs, path::PathBuf};

fn main() {
    windows_runtime::configure();
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("manifest dir"));
    let dist = root.join("../dist");
    if !dist.exists() {
        let _ = fs::create_dir_all(&dist);
    }
    tauri_build::build();
}
