use windows::{
    Win32::{
        Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM},
        Graphics::{
            Dwm::{
                DWMSBT_MAINWINDOW, DWMWA_SYSTEMBACKDROP_TYPE, DWMWA_USE_IMMERSIVE_DARK_MODE,
                DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DwmSetWindowAttribute,
            },
            Gdi::ScreenToClient,
        },
        System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW},
        UI::{
            HiDpi::GetDpiForWindow,
            Input::KeyboardAndMouse::ReleaseCapture,
            Shell::{DefSubclassProc, SetCurrentProcessExplicitAppUserModelID, SetWindowSubclass},
            WindowsAndMessaging::{
                GetClientRect, GetWindowRect, HTBOTTOM, HTBOTTOMLEFT, HTBOTTOMRIGHT, HTCLIENT,
                HTLEFT, HTMAXBUTTON, HTRIGHT, HTTOP, HTTOPLEFT, HTTOPRIGHT, IsZoomed, PostMessageW,
                SPI_GETCLIENTAREAANIMATION, SW_MAXIMIZE, SW_MINIMIZE, SW_RESTORE,
                SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SendMessageW, ShowWindow,
                SystemParametersInfoW, WM_CLOSE, WM_NCDESTROY, WM_NCHITTEST, WM_NCLBUTTONDBLCLK,
                WM_NCLBUTTONDOWN, WM_NCLBUTTONUP,
            },
        },
    },
    core::w,
};

/// Win32 窗口句柄的轻量封装；`0` 表示未取得句柄。
#[derive(Clone, Copy, Debug, Default)]
pub struct Platform {
    pub hwnd: isize,
}

/// 右上角最大化按钮的逻辑几何；`right_inset` 是按钮右边缘到客户区右边缘的距离。
#[derive(Clone, Copy, Debug)]
pub struct SnapButton {
    pub right_inset: f32,
    pub width: f32,
    pub top: f32,
    pub height: f32,
}

impl Platform {
    fn hwnd(self) -> Option<HWND> {
        (self.hwnd != 0).then_some(HWND(self.hwnd as *mut core::ffi::c_void))
    }

    pub fn configure(self, dark: bool, mica: bool) -> bool {
        let Some(hwnd) = self.hwnd() else {
            return false;
        };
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
        // 不调用 DwmExtendFrameIntoClientArea：它会把客户区当作边框绘制，
        // 透明区域退化成系统边框灰，与 GPUI 的表面输出不一致。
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

    pub fn update_dark_mode(self, dark: bool) {
        let Some(hwnd) = self.hwnd() else {
            return;
        };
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

    pub fn drag(self) {
        let Some(hwnd) = self.hwnd() else {
            return;
        };
        unsafe {
            let _ = ReleaseCapture();
            SendMessageW(
                hwnd,
                WM_NCLBUTTONDOWN,
                Some(WPARAM(2)), // HTCAPTION
                Some(LPARAM(0)),
            );
        }
    }

    pub fn double_click_titlebar(self) {
        let Some(hwnd) = self.hwnd() else {
            return;
        };
        unsafe {
            let _ = ReleaseCapture();
            SendMessageW(
                hwnd,
                WM_NCLBUTTONDBLCLK,
                Some(WPARAM(2)), // HTCAPTION
                Some(LPARAM(0)),
            );
        }
    }

    pub fn minimize(self) {
        if let Some(hwnd) = self.hwnd() {
            let _ = unsafe { ShowWindow(hwnd, SW_MINIMIZE) };
        }
    }

    pub fn toggle_maximize(self) {
        if let Some(hwnd) = self.hwnd() {
            let command = if self.is_maximized() {
                SW_RESTORE
            } else {
                SW_MAXIMIZE
            };
            let _ = unsafe { ShowWindow(hwnd, command) };
        }
    }

    pub fn close(self) {
        if let Some(hwnd) = self.hwnd() {
            let _ = unsafe { PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0)) };
        }
    }

    pub fn is_maximized(self) -> bool {
        self.hwnd()
            .is_some_and(|hwnd| unsafe { IsZoomed(hwnd).as_bool() })
    }

    pub fn client_size(self) -> (f32, f32) {
        let Some(hwnd) = self.hwnd() else {
            return (1180., 760.);
        };
        let mut rect = RECT::default();
        if unsafe { GetClientRect(hwnd, &mut rect) }.is_err() {
            return (1180., 760.);
        }
        (
            (rect.right - rect.left) as f32,
            (rect.bottom - rect.top) as f32,
        )
    }

    pub fn window_rect(self) -> Option<(f32, f32, f32, f32)> {
        let hwnd = self.hwnd()?;
        let mut rect = RECT::default();
        unsafe { GetWindowRect(hwnd, &mut rect) }.ok()?;
        Some((
            rect.left as f32,
            rect.top as f32,
            (rect.right - rect.left) as f32,
            (rect.bottom - rect.top) as f32,
        ))
    }

    pub fn scale_factor(self) -> f32 {
        // 通过窗口宽度与逻辑宽度无法可靠反推 DPI；这里用系统 DPI 的常见
        // 回退值，实际视口宽度由 winit 的 Resized 事件换算。
        1.0
    }

    /// 无边框窗口的边缘缩放：winit 在 Windows 上去掉 decorations 后仍保留
    /// WS_THICKFRAME，但需要命中测试返回 HTLEFT/HTTOP 等才进入系统缩放循环。
    pub fn install_resize(self) {
        let Some(hwnd) = self.hwnd() else {
            return;
        };
        unsafe {
            let _ = SetWindowSubclass(hwnd, Some(resize_proc), 1, 0);
        }
    }

    /// 让系统把自绘标题栏的最大化按钮当作非客户区按钮：命中返回 HTMAXBUTTON 后，
    /// Windows 11 才会在悬停时浮出 Snap Layouts，并接管最大化/还原点击。
    pub fn install_snap_layouts(self, button: SnapButton) {
        let Some(hwnd) = self.hwnd() else {
            return;
        };
        let data = Box::into_raw(Box::new(button)) as usize;
        if !unsafe { SetWindowSubclass(hwnd, Some(snap_proc), 2, data) }.as_bool() {
            drop(unsafe { Box::from_raw(data as *mut SnapButton) });
        }
    }
}

unsafe extern "system" fn snap_proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _id: usize,
    data: usize,
) -> LRESULT {
    // 系统只负责 Snap Layouts 浮出，不会替自绘窗口处理最大化按钮的点击；
    // 在非客户区按下/抬起都截住，直接切换窗口状态，避免 Rune 再收到一次。
    if matches!(message, WM_NCLBUTTONDOWN | WM_NCLBUTTONUP) && wparam.0 as u32 == HTMAXBUTTON {
        if message == WM_NCLBUTTONDOWN {
            let command = if unsafe { IsZoomed(hwnd) }.as_bool() {
                SW_RESTORE
            } else {
                SW_MAXIMIZE
            };
            let _ = unsafe { ShowWindow(hwnd, command) };
        }
        return LRESULT(0);
    }
    let result = unsafe { DefSubclassProc(hwnd, message, wparam, lparam) };
    if message == WM_NCDESTROY {
        if data != 0 {
            drop(unsafe { Box::from_raw(data as *mut SnapButton) });
        }
        return result;
    }
    if message != WM_NCHITTEST || result.0 != HTCLIENT as isize || data == 0 {
        return result;
    }
    let packed = lparam.0 as u32;
    let mut point = POINT {
        x: (packed & 0xffff) as i16 as i32,
        y: (packed >> 16) as i16 as i32,
    };
    if !unsafe { ScreenToClient(hwnd, &mut point) }.as_bool() {
        return result;
    }
    let mut rect = RECT::default();
    if unsafe { GetClientRect(hwnd, &mut rect) }.is_err() {
        return result;
    }
    let button = unsafe { &*(data as *const SnapButton) };
    let dpi = unsafe { GetDpiForWindow(hwnd) };
    let scale = if dpi > 0 { dpi as f32 / 96. } else { 1. };
    let right = rect.right as f32 - button.right_inset * scale;
    let left = right - button.width * scale;
    let top = button.top * scale;
    let bottom = top + button.height * scale;
    let (x, y) = (point.x as f32, point.y as f32);
    if x >= left && x < right && y >= top && y < bottom {
        LRESULT(HTMAXBUTTON as isize)
    } else {
        result
    }
}

unsafe extern "system" fn resize_proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _id: usize,
    _data: usize,
) -> LRESULT {
    let result = unsafe { DefSubclassProc(hwnd, message, wparam, lparam) };
    if message != WM_NCHITTEST || result.0 != HTCLIENT as isize {
        return result;
    }
    let mut rect = RECT::default();
    if unsafe { GetWindowRect(hwnd, &mut rect) }.is_err() {
        return result;
    }
    let packed = lparam.0 as u32;
    let x = (packed & 0xffff) as i16 as i32;
    let y = (packed >> 16) as i16 as i32;
    let border = 6;
    let left = x <= rect.left + border;
    let right = x >= rect.right - border;
    let top = y <= rect.top + border;
    let bottom = y >= rect.bottom - border;
    let hit = match (left, right, top, bottom) {
        (true, _, true, _) => HTTOPLEFT,
        (_, true, true, _) => HTTOPRIGHT,
        (true, _, _, true) => HTBOTTOMLEFT,
        (_, true, _, true) => HTBOTTOMRIGHT,
        (true, _, _, _) => HTLEFT,
        (_, true, _, _) => HTRIGHT,
        (_, _, true, _) => HTTOP,
        (_, _, _, true) => HTBOTTOM,
        _ => return result,
    };
    LRESULT(hit as isize)
}

pub fn set_app_user_model_id() {
    let _ = unsafe { SetCurrentProcessExplicitAppUserModelID(w!("github-fork-sync-dioxus")) };
}

pub fn reduce_motion() -> bool {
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

pub fn system_dark() -> bool {
    let mut value: u32 = 1;
    let mut size = std::mem::size_of::<u32>() as u32;
    let result = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
            w!("AppsUseLightTheme"),
            RRF_RT_REG_DWORD,
            None,
            Some(&mut value as *mut _ as *mut core::ffi::c_void),
            Some(&mut size),
        )
    };
    result.is_ok() && value == 0
}
