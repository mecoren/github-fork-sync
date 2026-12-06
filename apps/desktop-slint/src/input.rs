//! winit 事件过滤：键盘快捷键、指针位置、窗口边界、系统主题与首次 DWM 配置。
//!
//! 键盘用物理键位映射（与 GPUI/egui 一致，不受输入法影响）；只有状态机
//! 消费了按键才阻止事件继续传给 Slint，否则文本输入等仍由 Slint 处理。

use std::cell::RefCell;
use std::rc::Rc;

use gfs_state::KeyMods;
use slint::winit_030::{
    EventResult, WinitWindowAccessor,
    winit::{
        event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent},
        keyboard::{KeyCode, ModifiersState, PhysicalKey},
    },
};

use crate::bridge::{self, Shared};

pub struct Filter {
    shared: Rc<RefCell<Shared>>,
    modifiers: ModifiersState,
    dwm_configured: bool,
}

impl Filter {
    pub fn new(shared: Rc<RefCell<Shared>>) -> Self {
        Self {
            shared,
            modifiers: ModifiersState::default(),
            dwm_configured: false,
        }
    }

    pub fn handle(&mut self, window: &slint::Window, event: &WindowEvent) -> EventResult {
        match event {
            WindowEvent::ModifiersChanged(modifiers) => {
                self.modifiers = modifiers.state();
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if event.state == ElementState::Pressed
                    && let Some(key) = key_name(event.physical_key)
                {
                    let mods = KeyMods {
                        control: self.modifiers.control_key(),
                        shift: self.modifiers.shift_key(),
                        alt: self.modifiers.alt_key(),
                    };
                    if bridge::handle_key(&self.shared, key, mods) {
                        return EventResult::PreventDefault;
                    }
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                let scale = window.scale_factor();
                let x = position.x as f32 / scale;
                let y = position.y as f32 / scale;
                bridge::pointer_moved(&self.shared, x, y);
            }
            WindowEvent::CursorLeft { .. } => {
                bridge::pointer_moved(&self.shared, -1., -1.);
            }
            WindowEvent::MouseInput { state, button, .. } => {
                let (x, y) = self.shared.borrow().pointer;
                let handled = match (button, state) {
                    (MouseButton::Left, ElementState::Pressed) => {
                        bridge::left_pressed(&self.shared, x, y)
                    }
                    (MouseButton::Left, ElementState::Released) => {
                        bridge::left_released(&self.shared, x, y)
                    }
                    (MouseButton::Right, ElementState::Pressed) => {
                        bridge::right_pressed(&self.shared, x, y)
                    }
                    _ => false,
                };
                if handled {
                    return EventResult::PreventDefault;
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let (dx, dy) = match delta {
                    MouseScrollDelta::LineDelta(x, y) => (*x, *y),
                    MouseScrollDelta::PixelDelta(position) => {
                        let per_line = crate::scroll::PIXELS_PER_LINE;
                        (position.x as f32 / per_line, position.y as f32 / per_line)
                    }
                };
                if bridge::wheel(&self.shared, dx, dy, self.modifiers.shift_key()) {
                    return EventResult::PreventDefault;
                }
            }
            WindowEvent::Resized(_)
            | WindowEvent::Moved(_)
            | WindowEvent::ScaleFactorChanged { .. } => {
                self.update_window(window);
            }
            WindowEvent::ThemeChanged(theme) => {
                let dark = *theme == slint::winit_030::winit::window::Theme::Dark;
                self.shared.borrow_mut().system_theme_changed(dark);
                bridge::commit(&self.shared);
            }
            WindowEvent::CloseRequested => {
                self.shared.borrow().state.save_settings();
            }
            _ => {}
        }
        EventResult::Propagate
    }

    /// 记录窗口外框位置/尺寸与视口宽度；第一次拿到窗口句柄时补上 DWM 属性。
    fn update_window(&mut self, window: &slint::Window) {
        let shared = self.shared.clone();
        let configured = self.dwm_configured;
        let done = window.with_winit_window(move |winit_window| {
            if !configured && let Some(hwnd) = crate::platform::hwnd(winit_window) {
                let (dark, mica) = {
                    let app = shared.borrow();
                    (app.dark, app.mica)
                };
                crate::platform::configure_window(hwnd, dark, mica);
            }
            if winit_window.is_minimized().unwrap_or(false) {
                return;
            }
            let scale = winit_window.scale_factor() as f32;
            let maximized = winit_window.is_maximized();
            let Ok(position) = winit_window.outer_position() else {
                return;
            };
            let size = winit_window.outer_size();
            let inner = winit_window.inner_size();
            let inner_width = inner.width as f32 / scale;
            let inner_height = inner.height as f32 / scale;
            {
                let mut app = shared.borrow_mut();
                app.set_maximized(maximized);
                app.viewport = (inner_width, inner_height);
                app.state.set_viewport_width(inner_width);
                app.window_bounds_changed(
                    (position.x as f32 / scale, position.y as f32 / scale),
                    (size.width as f32 / scale, size.height as f32 / scale),
                    maximized,
                );
                app.sync();
            }
            crate::bridge::ensure_animations(&shared);
            crate::bridge::arm_window_save(&shared);
        });
        if done.is_some() {
            self.dwm_configured = true;
        }
    }
}

/// 物理键位 → 状态机的键名；未列出的键交给 Slint 自己处理。
fn key_name(physical: PhysicalKey) -> Option<&'static str> {
    let PhysicalKey::Code(code) = physical else {
        return None;
    };
    Some(match code {
        KeyCode::Escape => "escape",
        KeyCode::Space => "space",
        KeyCode::Slash => "/",
        KeyCode::ArrowUp => "up",
        KeyCode::ArrowDown => "down",
        KeyCode::Home => "home",
        KeyCode::End => "end",
        KeyCode::PageUp => "pageup",
        KeyCode::PageDown => "pagedown",
        KeyCode::KeyF => "f",
        KeyCode::KeyB => "b",
        KeyCode::KeyA => "a",
        KeyCode::KeyC => "c",
        KeyCode::Digit1 => "1",
        KeyCode::Digit2 => "2",
        KeyCode::Digit3 => "3",
        _ => return None,
    })
}
