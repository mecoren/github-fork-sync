//! Windows 平台能力：系统明暗、外部链接、剪贴板与窗口几何追踪。

use std::sync::Arc;

use gfs_settings::SavedWindow;
use winit::dpi::{LogicalPosition, LogicalSize};

pub fn system_dark() -> bool {
    use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
    use windows::core::w;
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

/// 系统是否允许客户端区域动画（关闭时按减少动态效果处理）。
pub fn animations_enabled() -> bool {
    use windows::Win32::UI::WindowsAndMessaging::{
        SPI_GETCLIENTAREAANIMATION, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW,
    };
    let mut enabled: i32 = 1;
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            Some(&mut enabled as *mut i32 as *mut _),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    };
    ok.is_ok() && enabled != 0
}

/// 按设置打开外部链接；配置的浏览器不存在时退回系统默认浏览器。
pub fn open_url(url: &str, browser: Option<&str>) {
    if let Some(exe) = browser.filter(|exe| std::path::Path::new(exe).is_file()) {
        gfs_platform::browser::open_url_in(exe, url);
        return;
    }
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    use windows::core::HSTRING;
    let operation = HSTRING::from("open");
    let file = HSTRING::from(url);
    unsafe {
        ShellExecuteW(None, &operation, &file, None, None, SW_SHOWNORMAL);
    }
}

/// 写入 Unicode 文本到系统剪贴板。
pub fn copy_text(text: &str) -> bool {
    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::System::DataExchange::{
        CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
    };
    use windows::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock};
    use windows::Win32::System::Ole::CF_UNICODETEXT;
    let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
    let bytes = wide.len() * size_of::<u16>();
    unsafe {
        if OpenClipboard(None).is_err() {
            log::warn!("clipboard: OpenClipboard failed");
            return false;
        }
        let _ = EmptyClipboard();
        let mut ok = false;
        if let Ok(handle) = GlobalAlloc(GMEM_MOVEABLE, bytes) {
            let pointer = GlobalLock(handle);
            if !pointer.is_null() {
                std::ptr::copy_nonoverlapping(wide.as_ptr(), pointer as *mut u16, wide.len());
                let _ = GlobalUnlock(handle);
                ok = SetClipboardData(CF_UNICODETEXT.0 as u32, Some(HANDLE(handle.0))).is_ok();
            }
        }
        let _ = CloseClipboard();
        ok
    }
}

/// 保存的窗口摆放是否有效：宽高为正，位置不能是 Windows 隐藏窗口的屏幕外哨兵。
pub fn valid_window_bounds(bounds: &SavedWindow) -> bool {
    const OFFSCREEN: f32 = -10_000.;
    bounds.x.is_finite()
        && bounds.y.is_finite()
        && bounds.width.is_finite()
        && bounds.height.is_finite()
        && bounds.width >= 400.
        && bounds.height >= 300.
        && bounds.x > OFFSCREEN
        && bounds.y > OFFSCREEN
}

/// 应用启动后恢复保存的窗口位置/大小/最大化状态。
pub fn restore_window(window: &winit::window::Window, bounds: &SavedWindow) {
    if !valid_window_bounds(bounds) {
        return;
    }
    let scale = window.scale_factor() as f32;
    if scale <= 0.0 {
        return;
    }
    let outer = window.outer_size();
    let inner = window.inner_size();
    let frame_w = outer.width.saturating_sub(inner.width) as f32 / scale;
    let frame_h = outer.height.saturating_sub(inner.height) as f32 / scale;
    let target_w = (bounds.width - frame_w).max(980.0);
    let target_h = (bounds.height - frame_h).max(640.0);
    let _ = window.request_inner_size(LogicalSize::new(target_w as f64, target_h as f64));
    window.set_outer_position(LogicalPosition::new(bounds.x as f64, bounds.y as f64));
    if bounds.maximized {
        window.set_maximized(true);
    }
}

/// 主窗口句柄与上次观测到的几何；由定时系统轮询，供状态机防抖保存。
pub type WindowBoundsSnapshot = (i32, i32, i32, i32, bool);

pub struct WindowTracker {
    pub window: Option<Arc<winit::window::Window>>,
    pub last_bounds: std::cell::RefCell<Option<WindowBoundsSnapshot>>,
    pub last_normal: std::cell::RefCell<Option<(i32, i32, i32, i32)>>,
    pub last_dark: std::cell::Cell<bool>,
}

impl WindowTracker {
    pub fn new(window: Option<Arc<winit::window::Window>>, dark: bool) -> Self {
        Self {
            window,
            last_bounds: std::cell::RefCell::new(None),
            last_normal: std::cell::RefCell::new(None),
            last_dark: std::cell::Cell::new(dark),
        }
    }

    /// 读取当前窗口几何；与上次不同则返回逻辑像素的外框 bounds。
    pub fn poll_bounds(&self) -> Option<SavedWindow> {
        let window = self.window.as_ref()?;
        let scale = window.scale_factor() as f32;
        if scale <= 0.0 {
            return None;
        }
        let position = window.outer_position().ok()?;
        let size = window.outer_size();
        let maximized = window.is_maximized();
        let key = (
            position.x,
            position.y,
            size.width as i32,
            size.height as i32,
            maximized,
        );
        {
            let mut last = self.last_bounds.borrow_mut();
            if *last == Some(key) {
                return None;
            }
            *last = Some(key);
        }
        let mut normal = self.last_normal.borrow_mut();
        if !maximized && size.width > 0 && size.height > 0 {
            *normal = Some((
                position.x,
                position.y,
                size.width as i32,
                size.height as i32,
            ));
        }
        let (x, y, w, h) = normal.unwrap_or((
            position.x,
            position.y,
            size.width as i32,
            size.height as i32,
        ));
        let bounds = SavedWindow {
            x: x as f32 / scale,
            y: y as f32 / scale,
            width: w as f32 / scale,
            height: h as f32 / scale,
            maximized,
        };
        if valid_window_bounds(&bounds) {
            Some(bounds)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bounds(x: f32, y: f32, width: f32, height: f32) -> SavedWindow {
        SavedWindow {
            x,
            y,
            width,
            height,
            maximized: false,
        }
    }

    #[test]
    fn window_bounds_reject_offscreen_sentinels_and_small_sizes() {
        assert!(valid_window_bounds(&bounds(100.0, 100.0, 1180.0, 760.0)));
        assert!(!valid_window_bounds(&bounds(
            -32000.0, -32000.0, 1180.0, 760.0
        )));
        assert!(!valid_window_bounds(&bounds(0.0, 0.0, 0.0, 0.0)));
        assert!(!valid_window_bounds(&bounds(f32::NAN, 0.0, 1180.0, 760.0)));
    }
}
