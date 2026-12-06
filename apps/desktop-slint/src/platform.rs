//! Windows 平台能力：DWM 属性（暗色、圆角、Mica）、系统外观与「减少动态效果」、AUMID。
//! 与 egui 端的 platform.rs 同一套做法。

use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows::core::w;

#[cfg(target_os = "windows")]
use windows::Win32::{
    Foundation::HWND,
    Graphics::Dwm::{
        DWMSBT_MAINWINDOW, DWMWA_SYSTEMBACKDROP_TYPE, DWMWA_USE_IMMERSIVE_DARK_MODE,
        DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DwmSetWindowAttribute,
    },
    System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW},
    UI::{
        Shell::SetCurrentProcessExplicitAppUserModelID,
        WindowsAndMessaging::{
            SPI_GETCLIENTAREAANIMATION, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW,
        },
    },
};

/// 取 winit 窗口的 HWND。
pub fn hwnd(window: &slint::winit_030::winit::window::Window) -> Option<isize> {
    let handle = window.window_handle().ok()?;
    match handle.as_raw() {
        RawWindowHandle::Win32(win32) => Some(win32.hwnd.get()),
        _ => None,
    }
}

/// 系统是否使用深色应用主题（个性化注册表 AppsUseLightTheme = 0 即深色）。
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
    // 注意：不要调用 DwmExtendFrameIntoClientArea。它会把整个客户区
    // 当作窗口边框绘制，透明区域会显示边框灰，与 GPUI 的 Mica 输出不一致。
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
pub fn set_app_user_model_id() {
    let _ = unsafe { SetCurrentProcessExplicitAppUserModelID(w!("github-fork-sync-slint")) };
}

#[cfg(not(target_os = "windows"))]
pub fn set_app_user_model_id() {}

/// 首次启动时把窗口放在主显示器工作区的正中（逻辑坐标）。
pub fn centered_position(width: f32, height: f32) -> (f32, f32) {
    #[cfg(target_os = "windows")]
    {
        use windows::Win32::{
            Foundation::RECT,
            UI::{
                HiDpi::GetDpiForSystem,
                WindowsAndMessaging::{SPI_GETWORKAREA, SystemParametersInfoW},
            },
        };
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
            let scale = unsafe { GetDpiForSystem() } as f32 / 96.;
            let left = work.left as f32 / scale;
            let top = work.top as f32 / scale;
            let w = (work.right - work.left) as f32 / scale;
            let h = (work.bottom - work.top) as f32 / scale;
            return (left + (w - width) / 2., top + (h - height) / 2.);
        }
        (0., 0.)
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (width, height);
        (0., 0.)
    }
}

/// 用系统默认浏览器打开链接。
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

/// 把文本写入系统剪贴板（CF_UNICODETEXT）。
pub fn copy_text(text: &str) {
    #[cfg(target_os = "windows")]
    {
        use windows::Win32::Foundation::HANDLE;
        use windows::Win32::System::{
            DataExchange::{EmptyClipboard, OpenClipboard, SetClipboardData},
            Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock},
            Ole::CF_UNICODETEXT,
        };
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
