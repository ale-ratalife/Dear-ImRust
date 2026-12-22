//! Input state management

use crate::math::Vec2;
use crate::core::config::{Key, MouseButton, KeyMods};

/// Keyboard key data
#[derive(Debug, Clone, Default)]
pub struct KeyData {
    pub down: bool,
    pub down_duration: f32,
    pub down_duration_prev: f32,
    pub analog_value: f32,
}

/// Mouse button data
#[derive(Debug, Clone, Default)]
pub struct MouseButtonData {
    pub down: bool,
    pub down_duration: f32,
    pub down_duration_prev: f32,
    pub clicked: bool,
    pub double_clicked: bool,
    pub clicked_count: i32,
    pub clicked_pos: Vec2,
    pub clicked_time: f32,
}

/// Mouse data
#[derive(Debug, Clone, Default)]
pub struct MouseData {
    pub pos: Vec2,
    pub pos_prev: Vec2,
    pub delta: Vec2,
    pub wheel: f32,
    pub wheel_h: f32,
    pub buttons: [MouseButtonData; 5],
    pub hovered_viewport: u32,
    pub viewport_id: u32,
}

/// Input state for the frame
#[derive(Debug, Clone, Default)]
pub struct InputState {
    pub keys: [KeyData; 512],
    pub keys_down: [bool; 512],
    pub keys_down_duration: [f32; 512],
    pub keys_down_duration_prev: [f32; 512],
    pub mouse: MouseData,
    pub key_mods: KeyMods,
    pub want_capture_mouse: bool,
    pub want_capture_keyboard: bool,
    pub want_text_input: bool,
    pub want_set_mouse_pos: bool,
    pub mouse_pos: Vec2,
    pub mouse_pos_prev: Vec2,
    pub mouse_draw_cursor: bool,
    pub config_mac_os_x_behaviors: bool,
    pub config_input_text_cursor_blink: bool,
    pub config_input_text_enter_keep_active: bool,
    pub config_drag_click_to_input_text: bool,
    pub config_windows_resize_from_edges: bool,
    pub config_windows_move_from_title_bar_only: bool,
    pub config_memory_compact_timer: f32,
}

impl InputState {
    pub fn new() -> Self {
        Self {
            keys: [KeyData::default(); 512],
            keys_down: [false; 512],
            keys_down_duration: [0.0; 512],
            keys_down_duration_prev: [0.0; 512],
            mouse: MouseData::default(),
            key_mods: KeyMods::empty(),
            want_capture_mouse: false,
            want_capture_keyboard: false,
            want_text_input: false,
            want_set_mouse_pos: false,
            mouse_pos: Vec2::ZERO,
            mouse_pos_prev: Vec2::ZERO,
            mouse_draw_cursor: false,
            config_mac_os_x_behaviors: false,
            config_input_text_cursor_blink: true,
            config_input_text_enter_keep_active: false,
            config_drag_click_to_input_text: false,
            config_windows_resize_from_edges: true,
            config_windows_move_from_title_bar_only: false,
            config_memory_compact_timer: 60.0,
        }
    }

    pub fn is_key_down(&self, key: Key) -> bool {
        let idx = key as usize;
        if idx < self.keys_down.len() {
            self.keys_down[idx]
        } else {
            false
        }
    }

    pub fn is_key_pressed(&self, key: Key) -> bool {
        let idx = key as usize;
        if idx < self.keys_down.len() {
            self.keys_down[idx] && self.keys_down_duration[idx] == 0.0
        } else {
            false
        }
    }

    pub fn is_key_released(&self, key: Key) -> bool {
        let idx = key as usize;
        if idx < self.keys_down.len() {
            !self.keys_down[idx] && self.keys_down_duration_prev[idx] > 0.0
        } else {
            false
        }
    }

    pub fn is_mouse_down(&self, button: MouseButton) -> bool {
        let idx = button as usize;
        if idx < self.mouse.buttons.len() {
            self.mouse.buttons[idx].down
        } else {
            false
        }
    }

    pub fn is_mouse_clicked(&self, button: MouseButton) -> bool {
        let idx = button as usize;
        if idx < self.mouse.buttons.len() {
            self.mouse.buttons[idx].clicked
        } else {
            false
        }
    }

    pub fn is_mouse_double_clicked(&self, button: MouseButton) -> bool {
        let idx = button as usize;
        if idx < self.mouse.buttons.len() {
            self.mouse.buttons[idx].double_clicked
        } else {
            false
        }
    }
}