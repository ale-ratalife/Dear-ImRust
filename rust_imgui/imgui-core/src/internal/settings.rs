//! Settings management

use std::collections::HashMap;

/// Settings handler for persistent ImGui state
#[derive(Debug, Clone, Default)]
pub struct SettingsHandler {
    pub name: String,
    pub type_name_hash: u32,
    pub clear_all_fn: Option<fn()>,
    pub read_open_fn: Option<fn(&mut dyn FnMut(&str)) -> Option<Vec<u8>>>,
    pub read_line_fn: Option<fn(&[u8]) -> Option<&str>>,
    pub write_all_fn: Option<fn(&mut dyn FnMut(&[u8]))>,
    pub apply_all_fn: Option<fn()>,
}

impl SettingsHandler {
    pub fn new(name: &str, type_name_hash: u32) -> Self {
        Self {
            name: name.to_string(),
            type_name_hash,
            ..Default::default()
        }
    }
}

/// Settings manager
#[derive(Debug, Clone, Default)]
pub struct SettingsManager {
    pub handlers: Vec<SettingsHandler>,
    pub ini_data: HashMap<String, Vec<u8>>,
    pub ini_file_name: Option<String>,
    pub ini_saving_rate: f32,
    pub ini_pending: bool,
}

impl SettingsManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_handler(&mut self, handler: SettingsHandler) {
        self.handlers.push(handler);
    }

    pub fn get_handler(&mut self, type_name_hash: u32) -> Option<&mut SettingsHandler> {
        self.handlers.iter_mut().find(|h| h.type_name_hash == type_name_hash)
    }

    pub fn load_ini(&mut self, _filename: &str) {
        // Would load from file
    }

    pub fn save_ini(&mut self, _filename: &str) {
        // Would save to file
    }
}