//! Windows 平台能力：DWM 属性、系统外观、减少动态效果、AUMID、窗口查找、
//! 打开链接与剪贴板。与 Slint/egui 端同一套做法；CPUI 不暴露 HWND，
//! 因此用 EnumWindows 按进程 + 标题定位主窗口。

#[cfg(target_os = "windows")]
use windows::Win32::{
    Foundation::{HWND, LPARAM, RECT},
    Graphics::Dwm::{
        DWMSBT_MAINWINDOW, DWMWA_SYSTEMBACKDROP_TYPE, DWMWA_USE_IMMERSIVE_DARK_MODE,
        DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DwmSetWindowAttribute,
    },
    System::{
        DataExchange::{EmptyClipboard, OpenClipboard, SetClipboardData},
        Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock},
        Ole::CF_UNICODETEXT,
        Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW},
        Threading::GetCurrentProcessId,
    },
    UI::{
        HiDpi::GetDpiForSystem,
        Shell::SetCurrentProcessExplicitAppUserModelID,
        WindowsAndMessaging::{
            EnumWindows, GetWindowTextLengthW, GetWindowTextW, GetWindowThreadProcessId,
            IsWindowVisible, SPI_GETCLIENTAREAANIMATION, SPI_GETWORKAREA,
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW,
        },
    },
};
#[cfg(target_os = "windows")]
use windows::core::{BOOL, w};

/// 系统是否使用深色应用主题。
pub fn system_dark() -> bool {
    #[cfg(target_os = "windows")]
    {
        let mut value: u32 = 1;
        let mut size = std::mem::size_of::<u32>() as u32;
        let read = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                w!(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize"),
                w!("AppsUseLightTheme"),
                RRF_RT_REG_DWORD,
                None,
                Some(&mut value as *mut u32 as *mut _),
                Some(&mut size),
            )
        };
        read.is_ok() && value == 0
    }
    #[cfg(not(target_os = "windows"))]
    {
        false
    }
}

/// 系统「减少动态效果」。
pub fn reduce_motion() -> bool {
    #[cfg(target_os = "windows")]
    {
        let mut animations: i32 = 1;
        let result = unsafe {
            SystemParametersInfoW(
                SPI_GETCLIENTAREAANIMATION,
                0,
                Some(&mut animations as *mut _ as *mut core::ffi::c_void),
                SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
            )
        };
        result.is_ok() && animations == 0
    }
    #[cfg(not(target_os = "windows"))]
    {
        false
    }
}

#[cfg(target_os = "windows")]
pub fn configure_window(hwnd: isize, dark: bool, mica: bool) -> bool {
    let hwnd = HWND(hwnd as *mut core::ffi::c_void);
    let dark_value: i32 = i32::from(dark);
    let _ = unsafe {
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &dark_value as *const _ as *const core::ffi::c_void,
            std::mem::size_of::<i32>() as u32,
        )
    };
    let corner = DWMWCP_ROUND;
    let _ = unsafe {
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            &corner as *const _ as *const core::ffi::c_void,
            std::mem::size_of_val(&corner) as u32,
        )
    };
    if !mica {
        return false;
    }
    // 不调用 DwmExtendFrameIntoClientArea：它会把客户区当边框绘制。
    let backdrop = DWMSBT_MAINWINDOW;
    unsafe {
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_SYSTEMBACKDROP_TYPE,
            &backdrop as *const _ as *const core::ffi::c_void,
            std::mem::size_of_val(&backdrop) as u32,
        )
        .is_ok()
    }
}

#[cfg(not(target_os = "windows"))]
pub fn configure_window(_hwnd: isize, _dark: bool, _mica: bool) -> bool {
    false
}

#[cfg(target_os = "windows")]
pub fn update_dark_mode(hwnd: isize, dark: bool) {
    let hwnd = HWND(hwnd as *mut core::ffi::c_void);
    let value: i32 = i32::from(dark);
    let _ = unsafe {
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &value as *const _ as *const core::ffi::c_void,
            std::mem::size_of::<i32>() as u32,
        )
    };
}

#[cfg(not(target_os = "windows"))]
pub fn update_dark_mode(_hwnd: isize, _dark: bool) {}

#[cfg(target_os = "windows")]
pub fn set_app_user_model_id() {
    let _ = unsafe { SetCurrentProcessExplicitAppUserModelID(w!("github-fork-sync-cpui")) };
}

#[cfg(not(target_os = "windows"))]
pub fn set_app_user_model_id() {}

/// 按当前进程与窗口标题查找主窗口（首次需要设置 DWM 属性时调用）。
#[cfg(target_os = "windows")]
pub fn find_main_window(title: &str) -> Option<isize> {
    struct Search<'a> {
        pid: u32,
        title: &'a str,
        found: Option<isize>,
        area: i64,
    }
    unsafe extern "system" fn callback(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let search = unsafe { &mut *(lparam.0 as *mut Search<'_>) };
        let mut pid = 0u32;
        unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
        if pid != search.pid || !unsafe { IsWindowVisible(hwnd) }.as_bool() {
            return true.into();
        }
        let length = unsafe { GetWindowTextLengthW(hwnd) };
        if length <= 0 {
            return true.into();
        }
        let mut buffer = vec![0u16; length as usize + 1];
        let written = unsafe { GetWindowTextW(hwnd, &mut buffer) };
        let text = String::from_utf16_lossy(&buffer[..written as usize]);
        if text != search.title {
            return true.into();
        }
        let mut rect = RECT::default();
        if unsafe { windows::Win32::UI::WindowsAndMessaging::GetWindowRect(hwnd, &mut rect) }
            .is_ok()
        {
            let area = i64::from(rect.right - rect.left) * i64::from(rect.bottom - rect.top);
            if area > search.area {
                search.area = area;
                search.found = Some(hwnd.0 as isize);
            }
        }
        true.into()
    }

    let mut search = Search {
        pid: unsafe { GetCurrentProcessId() },
        title,
        found: None,
        area: 0,
    };
    unsafe {
        let _ = EnumWindows(
            Some(callback),
            LPARAM(&mut search as *mut Search<'_> as isize),
        );
    }
    search.found
}

#[cfg(not(target_os = "windows"))]
pub fn find_main_window(_title: &str) -> Option<isize> {
    None
}

/// 首次启动时把窗口放在主显示器工作区的正中（逻辑坐标）。
pub fn centered_position(width: f32, height: f32) -> (f32, f32) {
    #[cfg(target_os = "windows")]
    {
        let mut work = RECT::default();
        let ok = unsafe {
            SystemParametersInfoW(
                SPI_GETWORKAREA,
                0,
                Some(&mut work as *mut _ as *mut core::ffi::c_void),
                SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
            )
        };
        if ok.is_ok() {
            let scale = unsafe { GetDpiForSystem() } as f32 / 96.0;
            let left = work.left as f32 / scale;
            let top = work.top as f32 / scale;
            let w = (work.right - work.left) as f32 / scale;
            let h = (work.bottom - work.top) as f32 / scale;
            return (left + (w - width) / 2.0, top + (h - height) / 2.0);
        }
        (0.0, 0.0)
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (width, height);
        (0.0, 0.0)
    }
}

pub fn open_url(url: &str) {
    #[cfg(target_os = "windows")]
    {
        use windows::Win32::UI::Shell::ShellExecuteW;
        use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
        use windows::core::HSTRING;
        let operation = HSTRING::from("open");
        let file = HSTRING::from(url);
        unsafe {
            ShellExecuteW(None, &operation, &file, None, None, SW_SHOWNORMAL);
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        log::warn!("open_url is not implemented on this platform: {url}");
    }
}

pub fn copy_text(text: &str) {
    #[cfg(target_os = "windows")]
    {
        use windows::Win32::Foundation::HANDLE;
        let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
        let bytes = wide.len() * size_of::<u16>();
        unsafe {
            if OpenClipboard(None).is_err() {
                log::warn!("clipboard: OpenClipboard failed");
                return;
            }
            let _ = EmptyClipboard();
            if let Ok(handle) = GlobalAlloc(GMEM_MOVEABLE, bytes) {
                let pointer = GlobalLock(handle);
                if !pointer.is_null() {
                    std::ptr::copy_nonoverlapping(wide.as_ptr(), pointer as *mut u16, wide.len());
                    let _ = GlobalUnlock(handle);
                    let _ = SetClipboardData(CF_UNICODETEXT.0 as u32, Some(HANDLE(handle.0)));
                }
            }
            let _ = windows::Win32::System::DataExchange::CloseClipboard();
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        log::warn!("copy_text is not implemented on this platform: {text}");
    }
}
