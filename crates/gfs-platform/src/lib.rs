use windows::Win32::{Foundation::NTSTATUS, System::SystemInformation::OSVERSIONINFOW};

/// Mica is available from Windows 11 22H2 (build 22621), the first build
/// whose `DWMWA_SYSTEMBACKDROP_TYPE` the renderer supports.
pub fn supports_mica() -> bool {
    if std::env::args().any(|arg| arg == "--opaque-window") {
        return false;
    }
    os_build().is_some_and(|build| build >= 22_621)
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
