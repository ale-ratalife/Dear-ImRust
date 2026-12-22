//! Core ImGui types and context management

pub mod context;
pub mod ui;
pub mod config;
pub mod style;
pub mod window;
pub mod id_stack;
pub mod input;
pub mod clipboard;
pub mod settings;
pub mod docking;
pub mod viewport;

pub use context::{Context, ContextHook, ContextHookType, TableSortSpecs, TableColumnSortSpecs, KeyChord, KeyOwnerData};
pub use ui::{Ui, UiBuilder};
pub use crate::io::{Io, IoConfigFlags, KeyMods, InputFlags};
pub use config::{
    ConfigFlags, BackendFlags, ConfigVar, DebugConfigFlags,
    WindowClass, WindowFlags, ViewportFlags, DockNodeFlags,
    DockNodeState, ViewportPlatformMonitor,
    DragDropFlags, DragDropSourceFlags, DragDropAcceptFlags,
    TableFlags, TableColumnFlags, TableRowFlags, TableBgTarget,
    ColorEditFlags, ColorPickerFlags, PlotFlags, PlotAxisFlags,
    SliderFlags, InputTextFlags, TreeNodeFlags, SelectableFlags,
    ComboFlags, TabBarFlags, TabItemFlags, FocusedFlags, HoveredFlags,
    ChildFlags, ItemFlags, PopupFlags, Condition, Key, MouseButton,
    MouseCursor, Dir, SortDirection, DataType,
};
pub use style::{Style, StyleVar, StyleColor, StyleMod};
pub use window::{Window, WindowSettings, WindowTempData};
pub use id_stack::{IdStack, Id};
pub use input::{InputState, KeyData, MouseData};
pub use clipboard::{ClipboardBackend, ClipboardData};
pub use settings::{SettingsHandler, SettingsData};
pub use docking::{DockContext, DockNode, DockRequest};
pub use viewport::{Viewport, ViewportP, ViewportPlatformMonitor as PlatformMonitor};