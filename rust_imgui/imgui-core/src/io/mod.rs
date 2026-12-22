//! Input/Output handling

use crate::math::Vec2;
use bitflags::bitflags;

/// IO configuration flags
bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct IoConfigFlags: u32 {
        const NONE = 0;
        const NAV_ENABLE_KEYBOARD = 1 << 0;
        const NAV_ENABLE_GAMEPAD = 1 << 1;
        const NAV_ENABLE_SET_MOUSE_POS = 1 << 2;
        const NAV_NO_CAPTURE_KEYBOARD = 1 << 3;
        const NO_MOUSE_CURSOR_CHANGE = 1 << 4;
        const NO_MOUSE = 1 << 5;
    }
}

impl Default for IoConfigFlags {
    fn default() -> Self {
        IoConfigFlags::NAV_ENABLE_KEYBOARD | IoConfigFlags::NAV_ENABLE_GAMEPAD
    }
}

/// Key modifier flags
bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct KeyMods: u32 {
        const NONE = 0;
        const CTRL = 1 << 0;
        const SHIFT = 1 << 1;
        const ALT = 1 << 2;
        const SUPER = 1 << 3;
    }
}

impl Default for KeyMods {
    fn default() -> Self {
        KeyMods::NONE
    }
}

/// IO structure - main interface for platform backends
#[derive(Debug, Clone)]
pub struct Io {
    /// Configuration flags
    pub config_flags: IoConfigFlags,
    /// Backend flags
    pub backend_flags: crate::core::BackendFlags,
    /// Display size
    pub display_size: Vec2,
    /// Display framebuffer scale
    pub display_framebuffer_scale: Vec2,
    /// Delta time
    pub delta_time: f32,
    /// Inverted delta time (for fixed timestep)
    pub inv_delta_time: f32,
    /// Frame count
    pub frame_count: u64,
    /// Frame time
    pub frame_time: f64,
    /// Frame time previous
    pub frame_time_prev: f64,
    /// Font global scale
    pub font_global_scale: f32,
    /// Font allow user scaling
    pub font_allow_user_scaling: bool,
    /// Font default
    pub font_default: *mut crate::font::Font,
    /// Fonts
    pub fonts: *mut crate::font::FontAtlas,
    /// Font atlas
    pub font_atlas: *mut crate::font::FontAtlas,
    /// Mouse draw cursor
    pub mouse_draw_cursor: bool,
    /// Mouse position
    pub mouse_pos: Vec2,
    /// Mouse position previous frame
    pub mouse_pos_prev: Vec2,
    /// Mouse dragged max distance
    pub mouse_dragged_max_distance: [f32; 5],
    /// Mouse dragged max distance squared
    pub mouse_dragged_max_distance_squared: [f32; 5],
    /// Mouse down
    pub mouse_down: [bool; 5],
    /// Mouse down duration
    pub mouse_down_duration: [f32; 5],
    /// Mouse down duration previous frame
    pub mouse_down_duration_prev: [f32; 5],
    /// Mouse clicked
    pub mouse_clicked: [bool; 5],
    /// Mouse double clicked
    pub mouse_double_clicked: [bool; 5],
    /// Mouse clicked count
    pub mouse_clicked_count: [u16; 5],
    /// Mouse clicked last count
    pub mouse_clicked_last_count: [u16; 5],
    /// Mouse released
    pub mouse_released: [bool; 5],
    /// Mouse wheel
    pub mouse_wheel: f32,
    /// Mouse wheel horizontal
    pub mouse_wheel_h: f32,
    /// Mouse wheel request axis swap
    pub mouse_wheel_request_axis_swap: bool,
    /// Mouse hovered viewport
    pub mouse_hovered_viewport: crate::core::Id,
    /// Key map
    pub key_map: [crate::core::Key; 512],
    /// Keys down
    pub keys_down: [bool; 512],
    /// Keys down duration
    pub keys_down_duration: [f32; 512],
    /// Keys down duration previous frame
    pub keys_down_duration_prev: [f32; 512],
    /// Keys pressed
    pub keys_pressed: [bool; 512],
    /// Keys released
    pub keys_released: [bool; 512],
    /// Input queue
    pub input_queue: Vec<InputEvent>,
    /// Input queue characters
    pub input_queue_chars: Vec<char>,
    /// Want capture mouse
    pub want_capture_mouse: bool,
    /// Want capture keyboard
    pub want_capture_keyboard: bool,
    /// Want text input
    pub want_text_input: bool,
    /// Want set mouse pos
    pub want_set_mouse_pos: bool,
    /// Want save ini settings
    pub want_save_ini_settings: bool,
    /// Nav active
    pub nav_active: bool,
    /// Nav visible
    pub nav_visible: bool,
    /// Framerate
    pub framerate: f32,
    /// Metrics render vertices
    pub metrics_render_vertices: i32,
    /// Metrics render indices
    pub metrics_render_indices: i32,
    /// Metrics render windows
    pub metrics_render_windows: i32,
    /// Metrics active windows
    pub metrics_active_windows: i32,
    /// Metrics active allocations
    pub metrics_active_allocations: i32,
}

impl Default for Io {
    fn default() -> Self {
        Self::new()
    }
}

impl Io {
    /// Create new IO
    pub fn new() -> Self {
        let mut io = Self {
            config_flags: IoConfigFlags::default(),
            backend_flags: crate::core::BackendFlags::default(),
            display_size: Vec2::zero(),
            display_framebuffer_scale: Vec2::one(),
            delta_time: 1.0 / 60.0,
            inv_delta_time: 60.0,
            frame_count: 0,
            frame_time: 0.0,
            frame_time_prev: 0.0,
            font_global_scale: 1.0,
            font_allow_user_scaling: false,
            font_default: std::ptr::null_mut(),
            fonts: std::ptr::null_mut(),
            font_atlas: std::ptr::null_mut(),
            mouse_draw_cursor: false,
            mouse_pos: Vec2::new(-32768.0, -32768.0),
            mouse_pos_prev: Vec2::new(-32768.0, -32768.0),
            mouse_dragged_max_distance: [0.0; 5],
            mouse_dragged_max_distance_squared: [0.0; 5],
            mouse_down: [false; 5],
            mouse_down_duration: [-1.0; 5],
            mouse_down_duration_prev: [-1.0; 5],
            mouse_clicked: [false; 5],
            mouse_double_clicked: [false; 5],
            mouse_clicked_count: [0; 5],
            mouse_clicked_last_count: [0; 5],
            mouse_released: [false; 5],
            mouse_wheel: 0.0,
            mouse_wheel_h: 0.0,
            mouse_wheel_request_axis_swap: false,
            mouse_hovered_viewport: 0,
            key_map: [crate::core::Key::None; 512],
            keys_down: [false; 512],
            keys_down_duration: [-1.0; 512],
            keys_down_duration_prev: [-1.0; 512],
            keys_pressed: [false; 512],
            keys_released: [false; 512],
            input_queue: Vec::new(),
            input_queue_chars: Vec::new(),
            want_capture_mouse: false,
            want_capture_keyboard: false,
            want_text_input: false,
            want_set_mouse_pos: false,
            want_save_ini_settings: false,
            nav_active: false,
            nav_visible: false,
            framerate: 0.0,
            metrics_render_vertices: 0,
            metrics_render_indices: 0,
            metrics_render_windows: 0,
            metrics_active_windows: 0,
            metrics_active_allocations: 0,
        };

        // Set default key map
        io.set_default_key_map();
        io
    }

    /// Set default key map
    pub fn set_default_key_map(&mut self) {
        // Map ImGui keys to platform keys
        // This would be filled by platform backend
    }

    /// Add key event
    pub fn add_key_event(&mut self, key: crate::core::Key, down: bool) {
        let idx = key as usize;
        if idx < 512 {
            self.keys_down[idx] = down;
            if down {
                self.keys_down_duration[idx] = 0.0;
                self.keys_pressed[idx] = true;
            } else {
                self.keys_released[idx] = true;
            }
        }
    }

    /// Add key analog event
    pub fn add_key_analog_event(&mut self, key: crate::core::Key, down: bool, value: f32) {
        self.add_key_event(key, down);
    }

    /// Add mouse position event
    pub fn add_mouse_pos_event(&mut self, x: f32, y: f32) {
        self.mouse_pos = Vec2::new(x, y);
    }

    /// Add mouse button event
    pub fn add_mouse_button_event(&mut self, button: usize, down: bool) {
        if button < 5 {
            self.mouse_down[button] = down;
            if down {
                self.mouse_down_duration[button] = 0.0;
                self.mouse_clicked[button] = true;
                self.mouse_clicked_count[button] += 1;
            } else {
                self.mouse_released[button] = true;
            }
        }
    }

    /// Add mouse wheel event
    pub fn add_mouse_wheel_event(&mut self, wheel_x: f32, wheel_y: f32) {
        self.mouse_wheel_h += wheel_x;
        self.mouse_wheel += wheel_y;
    }

    /// Add focus event
    pub fn add_focus_event(&mut self, focused: bool) {
        // Handle focus
    }

    /// Add input character
    pub fn add_input_character(&mut self, c: char) {
        if c as u32 <= 0x10FFFF && c != '\0' {
            self.input_queue_chars.push(c);
        }
    }

    /// Add input characters UTF8
    pub fn add_input_characters_utf8(&mut self, s: &str) {
        for c in s.chars() {
            self.add_input_character(c);
        }
    }

    /// Clear input characters
    pub fn clear_input_characters(&mut self) {
        self.input_queue_chars.clear();
    }

    /// Get key data
    pub fn get_key_data(&self, key: crate::core::Key) -> &KeyData {
        // Would return key data
        unimplemented!()
    }

    /// Get key data mutably
    pub fn get_key_data_mut(&mut self, key: crate::core::Key) -> &mut KeyData {
        // Would return key data
        unimplemented!()
    }

    /// Is key down
    pub fn is_key_down(&self, key: crate::core::Key) -> bool {
        let idx = key as usize;
        idx < 512 && self.keys_down[idx]
    }

    /// Is key pressed
    pub fn is_key_pressed(&self, key: crate::core::Key, repeat: bool) -> bool {
        let idx = key as usize;
        if idx >= 512 {
            return false;
        }
        if repeat {
            self.keys_pressed[idx]
        } else {
            self.keys_pressed[idx] && self.keys_down_duration[idx] == 0.0
        }
    }

    /// Is key released
    pub fn is_key_released(&self, key: crate::core::Key) -> bool {
        let idx = key as usize;
        idx < 512 && self.keys_released[idx]
    }

    /// Get key press duration
    pub fn get_key_press_duration(&self, key: crate::core::Key) -> f32 {
        let idx = key as usize;
        if idx < 512 {
            self.keys_down_duration[idx]
        } else {
            -1.0
        }
    }

    /// Set key owner
    pub fn set_key_owner(&mut self, key: crate::core::Key, owner_id: crate::core::Id) {
        // Would set key owner
    }

    /// Test key owner
    pub fn test_key_owner(&self, key: crate::core::Key, owner_id: crate::core::Id) -> bool {
        // Would test key owner
        true
    }

    /// Shortcut
    pub fn shortcut(&self, chord: crate::core::KeyChord, owner_id: crate::core::Id, flags: crate::core::InputFlags) -> bool {
        // Would check shortcut
        false
    }

    /// Set next frame want capture mouse
    pub fn set_next_frame_want_capture_mouse(&mut self, want: bool) {
        self.want_capture_mouse = want;
    }

    /// Set next frame want capture keyboard
    pub fn set_next_frame_want_capture_keyboard(&mut self, want: bool) {
        self.want_capture_keyboard = want;
    }
}

/// Input event
#[derive(Debug, Clone)]
pub enum InputEvent {
    Key {
        key: crate::core::Key,
        down: bool,
        analog_value: f32,
    },
    MousePos {
        x: f32,
        y: f32,
    },
    MouseButton {
        button: usize,
        down: bool,
    },
    MouseWheel {
        wheel_x: f32,
        wheel_y: f32,
    },
    Focus {
        focused: bool,
    },
    Character {
        c: char,
    },
}

/// Key data
#[derive(Debug, Clone, Default)]
pub struct KeyData {
    pub down: bool,
    pub down_duration: f32,
    pub down_duration_prev: f32,
    pub analog_value: f32,
}

/// Input flags
bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct InputFlags: u32 {
        const NONE = 0;
        const REPEAT = 1 << 0;
        const UNTIL_RELEASE = 1 << 1;
        const CONDITIONAL = 1 << 2;
        const OWNER_NO_CONDITION = 1 << 3;
    }
}

impl Default for InputFlags {
    fn default() -> Self {
        InputFlags::NONE
    }
}