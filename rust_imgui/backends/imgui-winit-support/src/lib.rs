//! Winit platform backend for Dear ImRust

use std::collections::HashMap;
use std::time::Instant;
use imgui_core::{Context, Io, Vec2, Key, MouseButton, MouseCursor, ConfigFlags, BackendFlags};
use winit::{
    event::{Event, WindowEvent, KeyboardInput, ElementState, MouseScrollDelta, TouchPhase},
    event_loop::EventLoopWindowTarget,
    window::{Window, WindowId, CursorIcon},
    dpi::{LogicalPosition, PhysicalPosition, LogicalSize, PhysicalSize},
    keyboard::{KeyCode, KeyLocation, PhysicalKey},
};
use raw_window_handle::{HasWindowHandle, HasDisplayHandle};

/// HiDPI mode
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HiDpiMode {
    /// Default mode
    Default,
    /// Rounded scale factor
    Rounded,
    /// Exact scale factor
    Exact,
}

/// Winit platform
pub struct WinitPlatform {
    window: Option<winit::window::Window>,
    window_id: Option<WindowId>,
    time: Instant,
    mouse_pressed: [bool; 5],
    last_cursor: Option<CursorIcon>,
    cursor_locked: bool,
    hidpi_mode: HiDpiMode,
}

impl WinitPlatform {
    /// Initialize platform
    pub fn init(ctx: &mut Context) -> Self {
        ctx.io_mut().backend_flags |= BackendFlags::HAS_MOUSE_CURSORS | BackendFlags::HAS_SET_MOUSE_POS;

        Self {
            window: None,
            window_id: None,
            time: Instant::now(),
            mouse_pressed: [false; 5],
            last_cursor: None,
            cursor_locked: false,
            hidpi_mode: HiDpiMode::Default,
        }
    }

    /// Attach window
    pub fn attach_window(&mut self, io: &mut Io, window: &Window, hidpi_mode: HiDpiMode) {
        self.window = Some(window.clone());
        self.window_id = Some(window.id());
        self.hidpi_mode = hidpi_mode;

        let scale = self.get_scale_factor(window);
        io.display_framebuffer_scale = Vec2::new(scale, scale);

        let size = window.inner_size();
        io.display_size = Vec2::new(size.width as f32 / scale, size.height as f32 / scale);
    }

    /// Detach window
    pub fn detach_window(&mut self) {
        self.window = None;
        self.window_id = None;
    }

    /// Handle event
    pub fn handle_event(&mut self, io: &mut Io, window: &Window, event: &Event<()>) {
        match event {
            Event::WindowEvent { event, window_id, .. } => {
                if self.window_id != Some(*window_id) {
                    return;
                }
                self.handle_window_event(io, window, event);
            }
            Event::DeviceEvent { .. } => {
                // Handle device events if needed
            }
            _ => {}
        }
    }

    fn handle_window_event(&mut self, io: &mut Io, window: &Window, event: &WindowEvent) {
        match event {
            WindowEvent::Resized(size) => {
                let scale = self.get_scale_factor(window);
                io.display_size = Vec2::new(size.width as f32 / scale, size.height as f32 / scale);
                io.display_framebuffer_scale = Vec2::new(scale, scale);
            }
            WindowEvent::ScaleFactorChanged { scale_factor, .. } => {
                let scale = *scale_factor as f32;
                io.display_framebuffer_scale = Vec2::new(scale, scale);
            }
            WindowEvent::CloseRequested => {
                // Handled by application
            }
            WindowEvent::CursorMoved { position, .. } => {
                let scale = self.get_scale_factor(window);
                io.add_mouse_pos_event(
                    position.x as f32 / scale,
                    position.y as f32 / scale,
                );
            }
            WindowEvent::MouseInput { state, button, .. } => {
                let btn = self.winit_mouse_button(*button);
                if btn < 5 {
                    io.add_mouse_button_event(btn, *state == ElementState::Pressed);
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let (x, y) = match delta {
                    MouseScrollDelta::LineDelta(x, y) => (*x, *y),
                    MouseScrollDelta::PixelDelta(pos) => {
                        let scale = self.get_scale_factor(window);
                        (pos.x as f32 / scale, pos.y as f32 / scale)
                    }
                };
                io.add_mouse_wheel_event(x, y);
            }
            WindowEvent::KeyboardInput { event, .. } => {
                self.handle_keyboard_event(io, event);
            }
            WindowEvent::ReceivedCharacter(c) => {
                if *c != '\u{7f}' && *c != '\u{1b}' {
                    io.add_input_character(*c);
                }
            }
            WindowEvent::Focused(focused) => {
                io.add_focus_event(*focused);
            }
            WindowEvent::CursorLeft { .. } => {
                io.add_mouse_pos_event(-32768.0, -32768.0);
            }
            _ => {}
        }
    }

    fn handle_keyboard_event(&mut self, io: &mut Io, event: &KeyboardInput) {
        let key = self.winit_key_to_imgui(&event.physical_key, event.key_code);
        let down = event.state == ElementState::Pressed;

        if key != Key::None {
            io.add_key_event(key, down);
        }

        // Handle modifiers
        // This would need more detailed modifier handling
    }

    fn winit_key_to_imgui(&self, physical_key: &PhysicalKey, key_code: KeyCode) -> Key {
        match key_code {
            KeyCode::Tab => Key::Tab,
            KeyCode::ArrowLeft => Key::LeftArrow,
            KeyCode::ArrowRight => Key::RightArrow,
            KeyCode::ArrowUp => Key::UpArrow,
            KeyCode::ArrowDown => Key::DownArrow,
            KeyCode::PageUp => Key::PageUp,
            KeyCode::PageDown => Key::PageDown,
            KeyCode::Home => Key::Home,
            KeyCode::End => Key::End,
            KeyCode::Insert => Key::Insert,
            KeyCode::Delete => Key::Delete,
            KeyCode::Backspace => Key::Backspace,
            KeyCode::Space => Key::Space,
            KeyCode::Enter => Key::Enter,
            KeyCode::Escape => Key::Escape,
            KeyCode::ControlLeft => Key::LeftCtrl,
            KeyCode::ShiftLeft => Key::LeftShift,
            KeyCode::AltLeft => Key::LeftAlt,
            KeyCode::SuperLeft => Key::LeftSuper,
            KeyCode::ControlRight => Key::RightCtrl,
            KeyCode::ShiftRight => Key::RightShift,
            KeyCode::AltRight => Key::RightAlt,
            KeyCode::SuperRight => Key::RightSuper,
            KeyCode::ContextMenu => Key::Menu,
            KeyCode::Digit0 => Key::Key0,
            KeyCode::Digit1 => Key::Key1,
            KeyCode::Digit2 => Key::Key2,
            KeyCode::Digit3 => Key::Key3,
            KeyCode::Digit4 => Key::Key4,
            KeyCode::Digit5 => Key::Key5,
            KeyCode::Digit6 => Key::Key6,
            KeyCode::Digit7 => Key::Key7,
            KeyCode::Digit8 => Key::Key8,
            KeyCode::Digit9 => Key::Key9,
            KeyCode::KeyA => Key::A,
            KeyCode::KeyB => Key::B,
            KeyCode::KeyC => Key::C,
            KeyCode::KeyD => Key::D,
            KeyCode::KeyE => Key::E,
            KeyCode::KeyF => Key::F,
            KeyCode::KeyG => Key::G,
            KeyCode::KeyH => Key::H,
            KeyCode::KeyI => Key::I,
            KeyCode::KeyJ => Key::J,
            KeyCode::KeyK => Key::K,
            KeyCode::KeyL => Key::L,
            KeyCode::KeyM => Key::M,
            KeyCode::KeyN => Key::N,
            KeyCode::KeyO => Key::O,
            KeyCode::KeyP => Key::P,
            KeyCode::KeyQ => Key::Q,
            KeyCode::KeyR => Key::R,
            KeyCode::KeyS => Key::S,
            KeyCode::KeyT => Key::T,
            KeyCode::KeyU => Key::U,
            KeyCode::KeyV => Key::V,
            KeyCode::KeyW => Key::W,
            KeyCode::KeyX => Key::X,
            KeyCode::KeyY => Key::Y,
            KeyCode::KeyZ => Key::Z,
            KeyCode::F1 => Key::F1,
            KeyCode::F2 => Key::F2,
            KeyCode::F3 => Key::F3,
            KeyCode::F4 => Key::F4,
            KeyCode::F5 => Key::F5,
            KeyCode::F6 => Key::F6,
            KeyCode::F7 => Key::F7,
            KeyCode::F8 => Key::F8,
            KeyCode::F9 => Key::F9,
            KeyCode::F10 => Key::F10,
            KeyCode::F11 => Key::F11,
            KeyCode::F12 => Key::F12,
            KeyCode::F13 => Key::F13,
            KeyCode::F14 => Key::F14,
            KeyCode::F15 => Key::F15,
            KeyCode::F16 => Key::F16,
            KeyCode::F17 => Key::F17,
            KeyCode::F18 => Key::F18,
            KeyCode::F19 => Key::F19,
            KeyCode::F20 => Key::F20,
            KeyCode::F21 => Key::F21,
            KeyCode::F22 => Key::F22,
            KeyCode::F23 => Key::F23,
            KeyCode::F24 => Key::F24,
            KeyCode::Quote => Key::Apostrophe,
            KeyCode::Comma => Key::Comma,
            KeyCode::Minus => Key::Minus,
            KeyCode::Period => Key::Period,
            KeyCode::Slash => Key::Slash,
            KeyCode::Semicolon => Key::Semicolon,
            KeyCode::Equal => Key::Equal,
            KeyCode::BracketLeft => Key::LeftBracket,
            KeyCode::Backslash => Key::Backslash,
            KeyCode::BracketRight => Key::RightBracket,
            KeyCode::Backquote => Key::GraveAccent,
            KeyCode::CapsLock => Key::CapsLock,
            KeyCode::ScrollLock => Key::ScrollLock,
            KeyCode::NumLock => Key::NumLock,
            KeyCode::PrintScreen => Key::PrintScreen,
            KeyCode::Pause => Key::Pause,
            KeyCode::Numpad0 => Key::Keypad0,
            KeyCode::Numpad1 => Key::Keypad1,
            KeyCode::Numpad2 => Key::Keypad2,
            KeyCode::Numpad3 => Key::Keypad3,
            KeyCode::Numpad4 => Key::Keypad4,
            KeyCode::Numpad5 => Key::Keypad5,
            KeyCode::Numpad6 => Key::Keypad6,
            KeyCode::Numpad7 => Key::Keypad7,
            KeyCode::Numpad8 => Key::Keypad8,
            KeyCode::Numpad9 => Key::Keypad9,
            KeyCode::NumpadDecimal => Key::KeypadDecimal,
            KeyCode::NumpadDivide => Key::KeypadDivide,
            KeyCode::NumpadMultiply => Key::KeypadMultiply,
            KeyCode::NumpadSubtract => Key::KeypadSubtract,
            KeyCode::NumpadAdd => Key::KeypadAdd,
            KeyCode::NumpadEnter => Key::KeypadEnter,
            KeyCode::NumpadEqual => Key::KeypadEqual,
            _ => Key::None,
        }
    }

    fn winit_mouse_button(&self, button: winit::event::MouseButton) -> usize {
        match button {
            winit::event::MouseButton::Left => 0,
            winit::event::MouseButton::Right => 1,
            winit::event::MouseButton::Middle => 2,
            winit::event::MouseButton::Back => 3,
            winit::event::MouseButton::Forward => 4,
            _ => 0,
        }
    }

    fn get_scale_factor(&self, window: &Window) -> f32 {
        match self.hidpi_mode {
            HiDpiMode::Default => window.scale_factor() as f32,
            HiDpiMode::Rounded => window.scale_factor().round() as f32,
            HiDpiMode::Exact => window.scale_factor() as f32,
        }
    }

    /// Prepare frame
    pub fn prepare_frame(&mut self, io: &mut Io, window: &Window) {
        let now = Instant::now();
        io.delta_time = (now - self.time).as_secs_f32();
        self.time = now;

        if io.delta_time <= 0.0 {
            io.delta_time = 1.0 / 60.0;
        }

        io.frame_count += 1;
    }

    /// Prepare render
    pub fn prepare_render(&mut self, ui: &mut imgui_core::Ui, window: &Window) {
        // Update mouse cursor
        let cursor = self.imgui_mouse_cursor_to_winit(ui.ctx().mouse_cursor);
        if cursor != self.last_cursor {
            if let Some(w) = &self.window {
                w.set_cursor(cursor);
            }
            self.last_cursor = Some(cursor);
        }

        // Update mouse position if requested
        if io.want_set_mouse_pos {
            if let Some(w) = &self.window {
                let scale = self.get_scale_factor(w);
                let pos = LogicalPosition::new(
                    io.mouse_pos.x * scale,
                    io.mouse_pos.y * scale,
                );
                let _ = w.set_cursor_position(pos);
            }
            io.want_set_mouse_pos = false;
        }
    }

    fn imgui_mouse_cursor_to_winit(&self, cursor: MouseCursor) -> CursorIcon {
        match cursor {
            MouseCursor::None => CursorIcon::Default,
            MouseCursor::Arrow => CursorIcon::Default,
            MouseCursor::TextInput => CursorIcon::Text,
            MouseCursor::ResizeAll => CursorIcon::Move,
            MouseCursor::ResizeNS => CursorIcon::NsResize,
            MouseCursor::ResizeEW => CursorIcon::EwResize,
            MouseCursor::ResizeNESW => CursorIcon::NeswResize,
            MouseCursor::ResizeNWSE => CursorIcon::NwseResize,
            MouseCursor::Hand => CursorIcon::Pointer,
            MouseCursor::NotAllowed => CursorIcon::NotAllowed,
            _ => CursorIcon::Default,
        }
    }
}

/// Create winit platform
pub fn init(ctx: &mut Context) -> WinitPlatform {
    WinitPlatform::init(ctx)
}