//! Windows 窗口外观（圆角/暗色）、外链与剪贴板。
//!
//! iced 不直接暴露 DWM 与 Win32，这里通过 `window::raw_id` 拿到的 HWND
//! 补齐无边框窗口的系统集成；所有调用失败都静默降级为普通窗口。
use std::ffi::c_void;

use windows::{
    Win32::{
        Foundation::{HANDLE, HINSTANCE, HWND, LPARAM, WIN32_ERROR, WPARAM},
        Graphics::Dwm::{
            DWMWA_BORDER_COLOR, DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE,
            DwmSetWindowAttribute,
        },
        System::{
            DataExchange::{CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData},
            LibraryLoader::GetModuleHandleW,
            Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock},
            Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW},
        },
        UI::{
            Shell::ShellExecuteW,
            WindowsAndMessaging::{
                GetSystemMetrics, HICON, ICON_BIG, ICON_SMALL, IMAGE_ICON, IsIconic, IsZoomed,
                LR_SHARED, LoadImageW, SM_CXICON, SM_CXSMICON, SM_CYICON, SM_CYSMICON,
                SPI_GETCLIENTAREAANIMATION, SW_SHOWNORMAL, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
                SendMessageW, SystemParametersInfoW, WM_SETICON,
            },
        },
    },
    core::PCWSTR,
};

pub fn open_url(url: &str) {
    if url.is_empty() {
        return;
    }
    let operation = wide("open");
    let target = wide(url);
    unsafe {
        ShellExecuteW(
            None,
            PCWSTR(operation.as_ptr()),
            PCWSTR(target.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        );
    }
}

/// 直接写入 Windows 剪贴板，避免在同步动作里返回异步 Task。
pub fn copy_to_clipboard(text: &str) {
    let utf16: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
    let bytes = utf16.len() * std::mem::size_of::<u16>();
    unsafe {
        if OpenClipboard(None).is_err() {
            return;
        }
        let _ = EmptyClipboard();
        if let Ok(handle) = GlobalAlloc(GMEM_MOVEABLE, bytes) {
            let pointer = GlobalLock(handle);
            if !pointer.is_null() {
                std::ptr::copy_nonoverlapping(
                    utf16.as_ptr() as *const u8,
                    pointer as *mut u8,
                    bytes,
                );
                let _ = GlobalUnlock(handle);
                let _ = SetClipboardData(13, Some(HANDLE(handle.0))); // CF_UNICODETEXT
            }
        }
        let _ = CloseClipboard();
    }
}

/// 与 GPUI 端一致的窗口外观：
/// - 暗色模式使用沉浸式暗色标题栏；
/// - 圆角窗口；
/// - 去掉 DWM 边框，让界面自己的 1px 描边决定窗口边缘。
///
/// 不使用 Mica：wgpu 的 Win32 HWND surface 只支持 Opaque alpha 模式，
/// 透明根容器会被合成到黑色，因此 iced 端始终绘制不透明窗口背景。
pub fn apply_window_style(handle: u64, dark: bool) {
    let hwnd = HWND(handle as usize as *mut c_void);
    let dark: i32 = if dark { 1 } else { 0 };
    unsafe {
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &dark as *const i32 as *const c_void,
            std::mem::size_of::<i32>() as u32,
        );
        let corner: u32 = 2; // DWMWCP_ROUND
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            &corner as *const u32 as *const c_void,
            std::mem::size_of::<u32>() as u32,
        );
        let border: u32 = 0xFFFF_FFFE; // DWMWA_COLOR_NONE
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_BORDER_COLOR,
            &border as *const u32 as *const c_void,
            std::mem::size_of::<u32>() as u32,
        );
    }
}

/// 给窗口设置 exe 内嵌的应用图标（资源 ID 1），任务栏与 Alt+Tab 才显示正确图标。
/// GPUI 的窗口类自带图标；iced/winit 默认不设置，需要在 HWND 创建后补上。
pub fn apply_window_icon(handle: u64) {
    let hwnd = HWND(handle as usize as *mut c_void);
    let Ok(module) = (unsafe { GetModuleHandleW(None) }) else {
        return;
    };
    let instance = HINSTANCE(module.0);
    unsafe {
        let sizes = [
            (
                ICON_BIG,
                GetSystemMetrics(SM_CXICON),
                GetSystemMetrics(SM_CYICON),
            ),
            (
                ICON_SMALL,
                GetSystemMetrics(SM_CXSMICON),
                GetSystemMetrics(SM_CYSMICON),
            ),
        ];
        for (kind, width, height) in sizes {
            let Ok(icon) = LoadImageW(
                Some(instance),
                // MAKEINTRESOURCE(1)：build.rs 写入的图标组。
                // 资源 ID 1 需要指针值 1；`dangling::<u16>()` 是 2，会读错资源。
                PCWSTR(std::ptr::without_provenance(1)),
                IMAGE_ICON,
                width,
                height,
                LR_SHARED,
            ) else {
                continue;
            };
            // 两个尺寸共用同一资源，LR_SHARED 由系统管理生命周期。
            let icon: HICON = HICON(icon.0);
            SendMessageW(
                hwnd,
                WM_SETICON,
                Some(WPARAM(kind as usize)),
                Some(LPARAM(icon.0 as isize)),
            );
        }
    }
}

/// 窗口是否处于最小化状态。最小化时 Resized/Moved 会报告占位尺寸与屏幕外坐标，
/// 不能写入窗口设置，否则下次启动会恢复到不可用的大小/位置。
pub fn is_minimized(handle: u64) -> bool {
    let hwnd = HWND(handle as usize as *mut c_void);
    unsafe { IsIconic(hwnd).as_bool() }
}

/// 窗口是否处于最大化状态。最大化期间系统会报告一个屏幕外的“还原位置”，
/// 记录它会破坏取消最大化后的窗口位置。
pub fn is_maximized(handle: u64) -> bool {
    let hwnd = HWND(handle as usize as *mut c_void);
    unsafe { IsZoomed(hwnd).as_bool() }
}

/// 系统“应用使用浅色主题”设置；读不到时按浅色处理。
pub fn system_dark_mode() -> bool {
    let subkey = wide(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize");
    let value = wide("AppsUseLightTheme");
    let mut data: u32 = 1;
    let mut size = std::mem::size_of::<u32>() as u32;
    let result = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            PCWSTR(subkey.as_ptr()),
            PCWSTR(value.as_ptr()),
            RRF_RT_REG_DWORD,
            None,
            Some(&mut data as *mut u32 as *mut c_void),
            Some(&mut size),
        )
    };
    result == WIN32_ERROR(0) && data == 0
}

/// Windows 的“显示动画”设置；关闭时与 GPUI 的 `reduce_motion` 一样停用动效。
pub fn reduce_motion() -> bool {
    let mut enabled: i32 = 1;
    let result = unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            Some(&mut enabled as *mut i32 as *mut c_void),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    };
    result.is_ok() && enabled == 0
}

fn wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}
