//! Settings/in INI persistence

use std::collections::HashMap;

/// Settings handler for custom data
pub trait SettingsHandler: Send + Sync {
    fn name(&self) -> &str;
    fn type_name(&self) -> &str;
    fn read(&mut self, data: &mut SettingsData, ini: &str);
    fn write(&self, data: &SettingsData, ini: &mut String);
    fn apply(&self, data: &SettingsData);
}

/// Settings data container
#[derive(Debug, Clone, Default)]
pub struct SettingsData {
    pub data: HashMap<String, String>,
}

impl SettingsData {
    pub fn new() -> Self {
        Self {
            data: HashMap::new(),
        }
    }

    pub fn get(&self, key: &str) -> Option<&String> {
        self.data.get(key)
    }

    pub fn set(&mut self, key: String, value: String) {
        self.data.insert(key, value);
    }

    pub fn remove(&mut self, key: &str) -> Option<String> {
        self.data.remove(key)
    }

    pub fn clear(&mut self) {
        self.data.clear();
    }
}

/// INI file parser (simplified)
pub struct IniParser;

impl IniParser {
    pub fn parse(_data: &str) -> SettingsData {
        SettingsData::new()
    }

    pub fn write(_data: &SettingsData) -> String {
        String::new()
    }
}