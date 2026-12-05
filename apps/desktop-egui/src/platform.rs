use raw_window_handle::{HasWindowHandle, RawWindowHandle};

#[cfg(target_os = "windows")]
use windows::{
    Win32::{
        Foundation::HWND,
        Graphics::Dwm::{
            DWMSBT_MAINWINDOW, DWMWA_SYSTEMBACKDROP_TYPE, DWMWA_USE_IMMERSIVE_DARK_MODE,
            DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DwmSetWindowAttribute,
        },
        UI::{
            Shell::SetCurrentProcessExplicitAppUserModelID,
            WindowsAndMessaging::{
                SPI_GETCLIENTAREAANIMATION, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
                SystemParametersInfoW,
            },
        },
    },
    core::w,
};

pub fn hwnd(handle: &impl HasWindowHandle) -> Option<isize> {
    let handle = handle.window_handle().ok()?;
    match handle.as_raw() {
        RawWindowHandle::Win32(win32) => Some(win32.hwnd.get()),
        _ => None,
    }
}

#[cfg(target_os = "windows")]
pub fn configure_window(hwnd: isize, dark: bool, mica: bool) -> bool {
    let hwnd = HWND(hwnd as *mut core::ffi::c_void);
    let dark_value: i32 = i32::from(dark);
    let dark_ok = unsafe {
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &dark_value as *const _ as *const core::ffi::c_void,
            std::mem::size_of::<i32>() as u32,
        )
        .is_ok()
    };
    let _ = dark_ok;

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
    // 当作窗口边框绘制，透明区域会显示边框灰（#f3f3f3），与 GPUI 的
    // DirectComposition + Mica 输出不一致。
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
    let _ = unsafe { SetCurrentProcessExplicitAppUserModelID(w!("github-fork-sync-egui")) };
}

#[cfg(not(target_os = "windows"))]
pub fn set_app_user_model_id() {}

/// 指针是否落在无边框窗口的边缘，用于 BeginResize。
pub fn resize_edge(
    pos: egui::Pos2,
    rect: egui::Rect,
    border: f32,
) -> Option<egui::ResizeDirection> {
    use egui::ResizeDirection::*;
    let left = pos.x <= rect.left() + border;
    let right = pos.x >= rect.right() - border;
    let top = pos.y <= rect.top() + border;
    let bottom = pos.y >= rect.bottom() - border;
    match (left, right, top, bottom) {
        (true, _, true, _) => Some(NorthWest),
        (_, true, true, _) => Some(NorthEast),
        (true, _, _, true) => Some(SouthWest),
        (_, true, _, true) => Some(SouthEast),
        (true, _, _, _) => Some(West),
        (_, true, _, _) => Some(East),
        (_, _, true, _) => Some(North),
        (_, _, _, true) => Some(South),
        _ => None,
    }
}
