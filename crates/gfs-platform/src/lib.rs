//! 跨应用复用的 Windows 平台能力：Mica 探测、原生窗口操作与浏览器探测。
//!
//! 窗口句柄相关能力（无边框缩放、DWM 外观、标题栏拖动）从 Dioxus 端下沉
//! 到这里，避免平台代码散落在 `apps/` 中。

pub mod browser;
pub mod window;

use windows::Win32::{Foundation::NTSTATUS, System::SystemInformation::OSVERSIONINFOW};

/// Mica is available from Windows 11 22H2 (build 22621), the first build
/// whose `DWMWA_SYSTEMBACKDROP_TYPE` the renderer supports.
pub fn supports_mica() -> bool {
    if std::env::args().any(|arg| arg == "--opaque-window") {
        return false;
    }
    os_build().is_some_and(|build| build >= 22_621)
}

/// Windows 11 起支持 Snap Layouts 浮出；Windows 10 无此交互。
pub fn supports_snap_layouts() -> bool {
    os_build().is_some_and(|build| build >= 22_000)
}

fn os_build() -> Option<u32> {
    #[link(name = "ntdll")]
    unsafe extern "system" {
        fn RtlGetVersion(info: *mut OSVERSIONINFOW) -> NTSTATUS;
    }
    static BUILD: std::sync::OnceLock<Option<u32>> = std::sync::OnceLock::new();
    *BUILD.get_or_init(|| {
        let mut info = OSVERSIONINFOW {
            dwOSVersionInfoSize: std::mem::size_of::<OSVERSIONINFOW>() as u32,
            ..Default::default()
        };
        unsafe { RtlGetVersion(&mut info) }
            .is_ok()
            .then_some(info.dwBuildNumber)
    })
}
