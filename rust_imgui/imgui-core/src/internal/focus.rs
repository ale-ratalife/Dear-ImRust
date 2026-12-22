//! Focus management

/// Focus scope
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct FocusScope(pub u32);

/// Focus manager
#[derive(Debug, Clone, Default)]
pub struct FocusManager {
    pub scope_stack: Vec<FocusScope>,
    pub current_scope: FocusScope,
    pub next_focus_id: u32,
    pub prev_focus_id: u32,
    pub active_id: u32,
    pub active_id_is_alive: bool,
    pub active_id_source: u32,
    pub hover_id: u32,
    pub hover_id_previous_frame: u32,
    pub hover_id_allow_overlap: bool,
    pub hover_id_delayed: bool,
    pub nav_id: u32,
    pub nav_layer: u32,
    pub nav_focus_scope_id: u32,
    pub nav_disable_highlight: bool,
    pub nav_disable_mouse_hover: bool,
}

impl FocusManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push_focus_scope(&mut self, scope: FocusScope) {
        self.scope_stack.push(self.current_scope);
        self.current_scope = scope;
    }

    pub fn pop_focus_scope(&mut self) {
        if let Some(scope) = self.scope_stack.pop() {
            self.current_scope = scope;
        }
    }
}