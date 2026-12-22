//! Clipboard backend

/// Clipboard backend trait
pub trait ClipboardBackend: Send + Sync {
    fn get_text(&self) -> Option<String>;
    fn set_text(&mut self, text: &str);
}

/// Default clipboard implementation
#[derive(Debug, Default)]
pub struct ClipboardData {
    pub text: String,
}

impl ClipboardBackend for ClipboardData {
    fn get_text(&self) -> Option<String> {
        if self.text.is_empty() {
            None
        } else {
            Some(self.text.clone())
        }
    }

    fn set_text(&mut self, text: &str) {
        self.text = text.to_string();
    }
}

/// Platform clipboard (stub)
#[cfg(target_os = "windows")]
pub mod platform {
    use super::ClipboardBackend;

    pub struct WindowsClipboard;

    impl WindowsClipboard {
        pub fn new() -> Self {
            Self
        }
    }

    impl ClipboardBackend for WindowsClipboard {
        fn get_text(&self) -> Option<String> {
            None // TODO: Implement Windows clipboard
        }

        fn set_text(&mut self, _text: &str) {
            // TODO: Implement Windows clipboard
        }
    }
}