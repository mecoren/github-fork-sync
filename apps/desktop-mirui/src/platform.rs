//! Windows 平台能力：系统明暗、外部链接、剪贴板与窗口几何追踪。

use std::sync::Arc;

use gfs_settings::SavedWindow;
use winit::dpi::LogicalPosition;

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

/// 应用启动后立即恢复保存的窗口位置/最大化状态。
pub fn restore_window(window: &winit::window::Window, bounds: &SavedWindow) {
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
    pub last_dark: std::cell::Cell<bool>,
}

impl WindowTracker {
    pub fn new(window: Option<Arc<winit::window::Window>>, dark: bool) -> Self {
        Self {
            window,
            last_bounds: std::cell::RefCell::new(None),
            last_dark: std::cell::Cell::new(dark),
        }
    }

    /// 读取当前窗口几何；与上次不同则返回逻辑像素 bounds。
    pub fn poll_bounds(&self) -> Option<SavedWindow> {
        let window = self.window.as_ref()?;
        let scale = window.scale_factor() as f32;
        if scale <= 0.0 {
            return None;
        }
        let position = window.outer_position().ok()?;
        let size = window.inner_size();
        let maximized = window.is_maximized();
        let key = (
            position.x,
            position.y,
            size.width as i32,
            size.height as i32,
            maximized,
        );
        let mut last = self.last_bounds.borrow_mut();
        if *last == Some(key) {
            return None;
        }
        *last = Some(key);
        Some(SavedWindow {
            x: position.x as f32 / scale,
            y: position.y as f32 / scale,
            width: size.width as f32 / scale,
            height: size.height as f32 / scale,
            maximized,
        })
    }
}
