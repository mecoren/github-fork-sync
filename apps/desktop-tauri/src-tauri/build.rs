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
    // custom-protocol 会把 dist 静态嵌入二进制；dist 为空时会得到一个空白窗口，
    // 这里提前失败并给出可执行的修复命令。
    if env::var_os("CARGO_FEATURE_CUSTOM_PROTOCOL").is_some() && !dist.join("index.html").exists() {
        panic!(
            "Tauri 前端资源缺失：请先在 apps/desktop-tauri 执行 `pnpm install` 与 `pnpm build` 后再编译"
        );
    }
    tauri_build::build();
}
