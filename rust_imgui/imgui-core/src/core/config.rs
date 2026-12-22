//! Configuration flags and variables for ImGui

use bitflags::bitflags;
use crate::math::Vec2;

/// Main configuration flags (ImGuiConfigFlags)
bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct ConfigFlags: u32 {
        /// Enable keyboard navigation
        const NAV_ENABLE_KEYBOARD       = 1 << 0;
        /// Enable gamepad navigation
        const NAV_ENABLE_GAMEPAD        = 1 << 1;
        /// Enable docking
        const DOCKING_ENABLE            = 1 << 2;
        /// Enable viewport support
        const VIEWPORTS_ENABLE          = 1 << 3;
        /// Disable user changing mouse cursor
        const NO_MOUSE_CURSOR_CHANGE    = 1 << 4;
        /// Disable user changing window title
        const NO_WINDOW_TITLE_CHANGE    = 1 << 5;
        /// Disable default .ini file handling
        const NO_INI_FILE               = 1 << 6;
        /// Disable default .ini file handling (legacy)
        const NO_INI_FILE_LEGACY        = 1 << 7;
        /// Disable default .log file handling
        const NO_LOG_FILE               = 1 << 8;
        /// Disable capturing keyboard input
        const NO_KEYBOARD_NAV           = 1 << 9;
        /// Disable capturing mouse input
        const NO_MOUSE_NAV              = 1 << 10;
        /// Enable text input with IME
        const IME_ENABLE                = 1 << 11;
        /// Enable drag and drop
        const DRAG_DROP_ENABLE          = 1 << 12;
        /// Enable tab navigation with Tab/Shift+Tab
        const TAB_NAV_ENABLE            = 1 << 13;
        /// Enable highlight of focused window
        const HIGHLIGHT_FOCUSED_WINDOW  = 1 << 14;
    }
}

impl Default for ConfigFlags {
    fn default() -> Self {
        ConfigFlags::NAV_ENABLE_KEYBOARD
            | ConfigFlags::NAV_ENABLE_GAMEPAD
            | ConfigFlags::DOCKING_ENABLE
            | ConfigFlags::DRAG_DROP_ENABLE
            | ConfigFlags::TAB_NAV_ENABLE
    }
}

/// Backend flags (ImGuiBackendFlags)
bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct BackendFlags: u32 {
        /// Backend supports platform clipboard
        const PLATFORM_HAS_CLIPBOARD         = 1 << 0;
        /// Backend supports platform IME
        const PLATFORM_HAS_IME               = 1 << 1;
        /// Backend supports mouse cursors
        const HAS_MOUSE_CURSORS              = 1 << 2;
        /// Backend supports setting mouse position
        const HAS_SET_MOUSE_POS              = 1 << 3;
        /// Backend supports gamepad
        const HAS_GAMEPAD                    = 1 << 4;
        /// Backend supports viewport
        const PLATFORM_HAS_VIEWPORTS         = 1 << 5;
        /// Backend supports multiple mouse sources
        const HAS_MOUSE_HOVERED_VIEWPORT     = 1 << 6;
        /// Backend supports renderer viewports
        const RENDERER_HAS_VIEWPORTS         = 1 << 7;
        /// Backend supports renderer textures
        const RENDERER_HAS_TEXTURES          = 1 << 8;
    }
}

impl Default for BackendFlags {
    fn default() -> Self {
        BackendFlags::empty()
    }
}

/// Configuration variables (ImGuiConfigVar)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum ConfigVar {
    /// Double-click time in seconds
    DoubleClickDelay = 0,
    /// Double-click max distance
    DoubleClickRadius = 1,
    /// Drag threshold
    DragClickThreshold = 2,
    /// Scroll speed
    ScrollSpeed = 3,
    /// Scrollbar size
    ScrollbarSize = 4,
    /// Grab minimum size
    GrabMinSize = 5,
    /// Tab minimum width
    TabMinWidthForCloseButton = 6,
    /// Tab minimum width for close button
    TabMinWidthForUnselectedCloseButton = 7,
    /// Window resize from edges
    WindowsResizeFromEdges = 8,
    /// Window move from title bar only
    WindowsMoveFromTitleBarOnly = 9,
    /// Memory compact timer
    MemoryCompactTimer = 10,
    /// Docking transparent payload
    DockingTransparentPayload = 11,
    /// Docking with shift
    DockingWithShift = 12,
    /// Docking always tab bar
    DockingAlwaysTabBar = 13,
    /// Docking no split
    DockingNoSplit = 14,
}

impl ConfigVar {
    /// Get default value for this config variable
    pub fn default_value(self) -> f32 {
        match self {
            ConfigVar::DoubleClickDelay => 0.30,
            ConfigVar::DoubleClickRadius => 0.0,
            ConfigVar::DragClickThreshold => 6.0,
            ConfigVar::ScrollSpeed => 1.0,
            ConfigVar::ScrollbarSize => 14.0,
            ConfigVar::GrabMinSize => 10.0,
            ConfigVar::TabMinWidthForCloseButton => 0.0,
            ConfigVar::TabMinWidthForUnselectedCloseButton => 0.0,
            ConfigVar::WindowsResizeFromEdges => 1.0,
            ConfigVar::WindowsMoveFromTitleBarOnly => 0.0,
            ConfigVar::MemoryCompactTimer => 60.0,
            ConfigVar::DockingTransparentPayload => 0.0,
            ConfigVar::DockingWithShift => 0.0,
            ConfigVar::DockingAlwaysTabBar => 0.0,
            ConfigVar::DockingNoSplit => 0.0,
        }
    }
}

/// Debug configuration flags
bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct DebugConfigFlags: u32 {
        /// Show debug log window
        const DEBUG_LOG = 1 << 0;
        /// Show ID stack tool
        const ID_STACK_TOOL = 1 << 1;
        /// Show style editor
        const STYLE_EDITOR = 1 << 2;
        /// Show font atlas
        const FONT_ATLAS = 1 << 3;
        /// Show metrics window
        const METRICS = 1 << 4;
        /// Show debug window
        const DEBUG_WINDOW = 1 << 5;
        /// Show about window
        const ABOUT = 1 << 6;
        /// Show demo window
        const DEMO = 1 << 7;
        /// Show user guide
        const USER_GUIDE = 1 << 8;
        /// Show metrics
        const SHOW_METRICS = 1 << 9;
        /// Show debug log
        const SHOW_DEBUG_LOG = 1 << 10;
        /// Show ID stack tool
        const SHOW_ID_STACK_TOOL = 1 << 11;
        /// Debug break on error
        const BREAK_ON_ERROR = 1 << 12;
        /// Debug log active ID
        const LOG_ACTIVE_ID = 1 << 13;
        /// Debug log focus
        const LOG_FOCUS = 1 << 14;
        /// Debug log window
        const LOG_WINDOW = 1 << 15;
    }
}

impl Default for DebugConfigFlags {
    fn default() -> Self {
        DebugConfigFlags::empty()
    }
}

/// Color editing flags
bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct ColorEditFlags: u32 {
        /// No alpha component
        const NO_ALPHA = 1 << 0;
        /// No picker
        const NO_PICKER = 1 << 1;
        /// No options
        const NO_OPTIONS = 1 << 2;
        /// No small preview
        const NO_SMALL_PREVIEW = 1 << 3;
        /// No inputs
        const NO_INPUTS = 1 << 4;
        /// No tooltip
        const NO_TOOLTIP = 1 << 5;
        /// No label
        const NO_LABEL = 1 << 6;
        /// No side preview
        const NO_SIDE_PREVIEW = 1 << 7;
        /// No drag drop
        const NO_DRAG_DROP = 1 << 8;
        /// No border
        const NO_BORDER = 1 << 9;
        /// Alpha bar
        const ALPHA_BAR = 1 << 10;
        /// Alpha preview
        const ALPHA_PREVIEW = 1 << 11;
        /// Alpha preview half
        const ALPHA_PREVIEW_HALF = 1 << 12;
        /// HDR
        const HDR = 1 << 13;
        /// RGB mode
        const DISPLAY_RGB = 1 << 14;
        /// HSV mode
        const DISPLAY_HSV = 1 << 15;
        /// Hex mode
        const DISPLAY_HEX = 1 << 16;
        /// Uint8 mode
        const UINT8 = 1 << 17;
        /// Float mode
        const FLOAT = 1 << 18;
        /// Picker HUE bar
        const PICKER_HUE_BAR = 1 << 19;
        /// Picker HUE wheel
        const PICKER_HUE_WHEEL = 1 << 20;
        /// Input RGB
        const INPUT_RGB = 1 << 21;
        /// Input HSV
        const INPUT_HSV = 1 << 22;
        /// Input HEX
        const INPUT_HEX = 1 << 23;
        /// Default options mask
        const DEFAULT_OPTIONS = 1 << 24;
    }
}

impl Default for ColorEditFlags {
    fn default() -> Self {
        ColorEditFlags::DEFAULT_OPTIONS
    }
}

/// Slider flags
bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct SliderFlags: u32 {
        /// Clamp to zero
        const CLAMP_ZERO = 1 << 0;
        /// Logarithmic
        const LOGARITHMIC = 1 << 1;
        /// No round to format
        const NO_ROUND_TO_FORMAT = 1 << 2;
        /// No input
        const NO_INPUT = 1 << 3;
        /// Invalid mask (internal)
        const INVALID_MASK = 0x7000000F;
    }
}

impl Default for SliderFlags {
    fn default() -> Self {
        SliderFlags::empty()
    }
}

/// Input text flags
bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct InputTextFlags: u32 {
        /// Allow tab character
        const ALLOW_TAB_INPUT = 1 << 0;
        /// Ctrl+Enter for new line
        const CTRL_ENTER_FOR_NEW_LINE = 1 << 1;
        /// No horizontal scroll
        const NO_HORIZONTAL_SCROLL = 1 << 2;
        /// Always overwrite
        const ALWAYS_OVERWRITE = 1 << 3;
        /// Read only
        const READ_ONLY = 1 << 4;
        /// Password mode
        const PASSWORD = 1 << 5;
        /// No undo/redo
        const NO_UNDO_REDO = 1 << 6;
        /// Chars decimal
        const CHARS_DECIMAL = 1 << 7;
        /// Chars hexadecimal
        const CHARS_HEXADECIMAL = 1 << 8;
        /// Chars uppercase
        const CHARS_UPPERCASE = 1 << 9;
        /// Chars no blank
        const CHARS_NO_BLANK = 1 << 10;
        /// Auto select all
        const AUTO_SELECT_ALL = 1 << 11;
        /// Enter returns true
        const ENTER_RETURNS_TRUE = 1 << 12;
        /// Callback completion
        const CALLBACK_COMPLETION = 1 << 13;
        /// Callback history
        const CALLBACK_HISTORY = 1 << 14;
        /// Callback always
        const CALLBACK_ALWAYS = 1 << 15;
        /// Callback char filter
        const CALLBACK_CHAR_FILTER = 1 << 16;
        /// Callback resize
        const CALLBACK_RESIZE = 1 << 17;
        /// Callback edit
        const CALLBACK_EDIT = 1 << 18;
        /// Escape clears all
        const ESCAPE_CLEARS_ALL = 1 << 19;
        /// Ctrl+A selects all
        const CTRL_A_SELECTS_ALL = 1 << 20;
        /// No markup
        const NO_MARKUP = 1 << 21;
        /// Multiline
        const MULTILINE = 1 << 26;
        /// No markup (internal)
        const NO_MARKUP_INTERNAL = 1 << 27;
        /// Merge with defaults
        const MERGE_DEFAULTS = 1 << 28;
    }
}

impl Default for InputTextFlags {
    fn default() -> Self {
        InputTextFlags::empty()
    }
}

/// Tree node flags
bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct TreeNodeFlags: u32 {
        /// Selected
        const SELECTED = 1 << 0;
        /// Framed
        const FRAMED = 1 << 1;
        /// Allow item overlap
        const ALLOW_ITEM_OVERLAP = 1 << 2;
        /// No tree push on open
        const NO_TREE_PUSH_ON_OPEN = 1 << 3;
        /// No auto open on log
        const NO_AUTO_OPEN_ON_LOG = 1 << 4;
        /// Default open
        const DEFAULT_OPEN = 1 << 5;
        /// Open on double click
        const OPEN_ON_DOUBLE_CLICK = 1 << 6;
        /// Open on arrow
        const OPEN_ON_ARROW = 1 << 7;
        /// Leaf
        const LEAF = 1 << 8;
        /// Bullet
        const BULLET = 1 << 9;
        /// Frame padding
        const FRAME_PADDING = 1 << 10;
        /// Span avail width
        const SPAN_AVAIL_WIDTH = 1 << 11;
        /// Span full width
        const SPAN_FULL_WIDTH = 1 << 12;
        /// Nav left jumps back here
        const NAV_LEFT_JUMPS_BACK_HERE = 1 << 13;
        /// Collapsing header
        const COLLAPSING_HEADER = 1 << 20;
    }
}

impl Default for TreeNodeFlags {
    fn default() -> Self {
        TreeNodeFlags::empty()
    }
}

/// Selectable flags
bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct SelectableFlags: u32 {
        /// Don't close popups
        const DONT_CLOSE_POPUPS = 1 << 0;
        /// Span all columns
        const SPAN_ALL_COLUMNS = 1 << 1;
        /// Allow double click
        const ALLOW_DOUBLE_CLICK = 1 << 2;
        /// Disabled
        const DISABLED = 1 << 3;
        /// Allow item overlap
        const ALLOW_ITEM_OVERLAP = 1 << 4;
        /// No auto focus
        const NO_AUTO_FOCUS = 1 << 5;
        /// Highlight
        const HIGHLIGHT = 1 << 6;
    }
}

impl Default for SelectableFlags {
    fn default() -> Self {
        SelectableFlags::empty()
    }
}

/// Combo flags
bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct ComboFlags: u32 {
        /// Popup align left
        const POPUP_ALIGN_LEFT = 1 << 0;
        /// Height small
        const HEIGHT_SMALL = 1 << 1;
        /// Height regular
        const HEIGHT_REGULAR = 1 << 2;
        /// Height large
        const HEIGHT_LARGE = 1 << 3;
        /// Height largest
        const HEIGHT_LARGEST = 1 << 4;
        /// No arrow button
        const NO_ARROW_BUTTON = 1 << 5;
        /// No preview
        const NO_PREVIEW = 1 << 6;
        /// Height mask
        const HEIGHT_MASK = ComboFlags::HEIGHT_SMALL.bits() | ComboFlags::HEIGHT_REGULAR.bits() | ComboFlags::HEIGHT_LARGE.bits() | ComboFlags::HEIGHT_LARGEST.bits();
    }
}

impl Default for ComboFlags {
    fn default() -> Self {
        ComboFlags::empty()
    }
}

/// Tab bar flags
bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct TabBarFlags: u32 {
        /// Reorderable
        const REORDERABLE = 1 << 0;
        /// Auto select new tabs
        const AUTO_SELECT_NEW_TABS = 1 << 1;
        /// Tab list popup button
        const TAB_LIST_POPUP_BUTTON = 1 << 2;
        /// No close with middle mouse button
        const NO_CLOSE_WITH_MIDDLE_MOUSE_BUTTON = 1 << 3;
        /// No tab list scrolling buttons
        const NO_TAB_LIST_SCROLLING_BUTTONS = 1 << 4;
        /// No tooltip
        const NO_TOOLTIP = 1 << 5;
        /// Fitting policy resize down
        const FITTING_POLICY_RESIZE_DOWN = 1 << 6;
        /// Fitting policy scroll
        const FITTING_POLICY_SCROLL = 1 << 7;
        /// Fitting policy mask
        const FITTING_POLICY_MASK = TabBarFlags::FITTING_POLICY_RESIZE_DOWN.bits() | TabBarFlags::FITTING_POLICY_SCROLL.bits();
        /// Default
        const DEFAULT = TabBarFlags::REORDERABLE.bits();
    }
}

impl Default for TabBarFlags {
    fn default() -> Self {
        TabBarFlags::DEFAULT
    }
}

/// Tab item flags
bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct TabItemFlags: u32 {
        /// Unsaved document
        const UNSAVED_DOCUMENT = 1 << 0;
        /// Set selected
        const SET_SELECTED = 1 << 1;
        /// No close with middle mouse button
        const NO_CLOSE_WITH_MIDDLE_MOUSE_BUTTON = 1 << 2;
        /// No push id
        const NO_PUSH_ID = 1 << 3;
        /// No tooltip
        const NO_TOOLTIP = 1 << 4;
        /// No reorder
        const NO_REORDER = 1 << 5;
        /// Leading
        const LEADING = 1 << 6;
        /// Trailing
        const TRAILING = 1 << 7;
        /// No assumptions
        const NO_ASSUMPTIONS = 1 << 8;
    }
}

impl Default for TabItemFlags {
    fn default() -> Self {
        TabItemFlags::empty()
    }
}

/// Focus flags
bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct FocusedFlags: u32 {
        /// Child windows
        const CHILD_WINDOWS = 1 << 0;
        /// Root window
        const ROOT_WINDOW = 1 << 1;
        /// Any window
        const ANY_WINDOW = 1 << 2;
        /// No popup hierarchy
        const NO_POPUP_HIERARCHY = 1 << 3;
        /// Dock hierarchy
        const DOCK_HIERARCHY = 1 << 4;
        /// Root and child windows
        const ROOT_AND_CHILD_WINDOWS = FocusedFlags::ROOT_WINDOW.bits() | FocusedFlags::CHILD_WINDOWS.bits();
    }
}

impl Default for FocusedFlags {
    fn default() -> Self {
        FocusedFlags::empty()
    }
}

/// Hovered flags
bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct HoveredFlags: u32 {
        /// Child windows
        const CHILD_WINDOWS = 1 << 0;
        /// Root window
        const ROOT_WINDOW = 1 << 1;
        /// Any window
        const ANY_WINDOW = 1 << 2;
        /// No popup hierarchy
        const NO_POPUP_HIERARCHY = 1 << 3;
        /// Dock hierarchy
        const DOCK_HIERARCHY = 1 << 4;
        /// Allow when blocked by popup
        const ALLOW_WHEN_BLOCKED_BY_POPUP = 1 << 5;
        /// Allow when blocked by active item
        const ALLOW_WHEN_BLOCKED_BY_ACTIVE_ITEM = 1 << 6;
        /// Allow when overlapped by window
        const ALLOW_WHEN_OVERLAPPED_BY_WINDOW = 1 << 7;
        /// Allow when disabled
        const ALLOW_WHEN_DISABLED = 1 << 8;
        /// No nav override
        const NO_NAV_OVERRIDE = 1 << 9;
        /// Allow when overlapped
        const ALLOW_WHEN_OVERLAPPED = 1 << 10;
        /// Rect only
        const RECT_ONLY = 1 << 11;
        /// Root and child windows
        const ROOT_AND_CHILD_WINDOWS = HoveredFlags::ROOT_WINDOW.bits() | HoveredFlags::CHILD_WINDOWS.bits();
    }
}

impl Default for HoveredFlags {
    fn default() -> Self {
        HoveredFlags::empty()
    }
}

/// Dock node flags
bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct DockNodeFlags: u32 {
        /// None
        const NONE = 0;
        /// Keep alive only
        const KEEP_ALIVE_ONLY = 1 << 0;
        /// No dock in center
        const NO_DOCKING_IN_CENTER = 1 << 1;
        /// No dock in split
        const NO_DOCKING_IN_SPLIT = 1 << 2;
        /// No resize
        const NO_RESIZE = 1 << 3;
        /// Auto hide tab bar
        const AUTO_HIDE_TAB_BAR = 1 << 4;
        /// No undocking
        const NO_UNDOCKING = 1 << 5;
        /// No close button
        const NO_CLOSE_BUTTON = 1 << 6;
        /// No tab bar
        const NO_TAB_BAR = 1 << 7;
        /// Hidden tab bar
        const HIDDEN_TAB_BAR = 1 << 8;
        /// No window menu button
        const NO_WINDOW_MENU_BUTTON = 1 << 9;
        /// No close button (legacy)
        const NO_CLOSE_BUTTON_LEGACY = 1 << 10;
    }
}

impl Default for DockNodeFlags {
    fn default() -> Self {
        DockNodeFlags::NONE
    }
}

/// Drag drop flags
bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct DragDropFlags: u32 {
        /// None
        const NONE = 0;
        /// Source no preview tooltip
        const SOURCE_NO_PREVIEW_TOOLTIP = 1 << 0;
        /// Source no disable hover
        const SOURCE_NO_DISABLE_HOVER = 1 << 1;
        /// Source no hold to open others
        const SOURCE_NO_HOLD_TO_OPEN_OTHERS = 1 << 2;
        /// Source allow null ID
        const SOURCE_ALLOW_NULL_ID = 1 << 3;
        /// Source extern
        const SOURCE_EXTERN = 1 << 4;
        /// Source auto expire payload
        const SOURCE_AUTO_EXPIRE_PAYLOAD = 1 << 5;
        /// Accept before delivery
        const ACCEPT_BEFORE_DELIVERY = 1 << 6;
        /// Accept no draw default rect
        const ACCEPT_NO_DRAW_DEFAULT_RECT = 1 << 7;
        /// Accept no preview tooltip
        const ACCEPT_NO_PREVIEW_TOOLTIP = 1 << 8;
        /// Accept peek only
        const ACCEPT_PEEK_ONLY = 1 << 9;
    }
}

impl Default for DragDropFlags {
    fn default() -> Self {
        DragDropFlags::NONE
    }
}

/// Viewport flags
bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct ViewportFlags: u32 {
        /// None
        const NONE = 0;
        /// No decoration
        const NO_DECORATION = 1 << 0;
        /// No task bar icon
        const NO_TASK_BAR_ICON = 1 << 1;
        /// No focus on appearing
        const NO_FOCUS_ON_APPEARING = 1 << 2;
        /// No renderer clear
        const NO_RENDERER_CLEAR = 1 << 3;
        /// No inputs
        const NO_INPUTS = 1 << 4;
        /// No renderer clear (deprecated)
        const NO_RENDERER_CLEAR_DEPRECATED = 1 << 5;
        /// Top most
        const TOP_MOST = 1 << 6;
        /// Minimized
        const MINIMIZED = 1 << 7;
        /// No auto merge
        const NO_AUTO_MERGE = 1 << 8;
        /// Can host other viewports
        const CAN_HOST_OTHER_VIEWPORTS = 1 << 9;
        /// Is platform monitor
        const IS_PLATFORM_MONITOR = 1 << 10;
        /// Owned by app
        const OWNED_BY_APP = 1 << 11;
    }
}

impl Default for ViewportFlags {
    fn default() -> Self {
        ViewportFlags::NONE
    }
}

/// Window flags
bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct WindowFlags: u32 {
        /// None
        const NONE = 0;
        /// No title bar
        const NO_TITLE_BAR = 1 << 0;
        /// No resize
        const NO_RESIZE = 1 << 1;
        /// No move
        const NO_MOVE = 1 << 2;
        /// No scrollbar
        const NO_SCROLLBAR = 1 << 3;
        /// No scroll with mouse
        const NO_SCROLL_WITH_MOUSE = 1 << 4;
        /// No collapse
        const NO_COLLAPSE = 1 << 5;
        /// Always auto resize
        const ALWAYS_AUTO_RESIZE = 1 << 6;
        /// No background
        const NO_BACKGROUND = 1 << 7;
        /// No saved settings
        const NO_SAVED_SETTINGS = 1 << 8;
        /// No mouse inputs
        const NO_MOUSE_INPUTS = 1 << 9;
        /// Menu bar
        const MENU_BAR = 1 << 10;
        /// Horizontal scrollbar
        const HORIZONTAL_SCROLLBAR = 1 << 11;
        /// No focus on appearing
        const NO_FOCUS_ON_APPEARING = 1 << 12;
        /// No bring to front on focus
        const NO_BRING_TO_FRONT_ON_FOCUS = 1 << 13;
        /// Always vertical scrollbar
        const ALWAYS_VERTICAL_SCROLLBAR = 1 << 14;
        /// Always horizontal scrollbar
        const ALWAYS_HORIZONTAL_SCROLLBAR = 1 << 15;
        /// Always use window padding
        const ALWAYS_USE_WINDOW_PADDING = 1 << 16;
        /// No nav inputs
        const NO_NAV_INPUTS = 1 << 17;
        /// No nav focus
        const NO_NAV_FOCUS = 1 << 18;
        /// Unsaved document
        const UNSAVED_DOCUMENT = 1 << 19;
        /// No dock
        const NO_DOCKING = 1 << 20;
        /// Dock node
        const DOCK_NODE = 1 << 21;
        /// Viewport
        const VIEWPORT = 1 << 22;
        /// Child window
        const CHILD_WINDOW = 1 << 23;
        /// Tooltip
        const TOOLTIP = 1 << 24;
        /// Popup
        const POPUP = 1 << 25;
        /// Modal
        const MODAL = 1 << 26;
        /// Child menu
        const CHILD_MENU = 1 << 27;
        /// Dock node host
        const DOCK_NODE_HOST = 1 << 28;
    }
}

impl Default for WindowFlags {
    fn default() -> Self {
        WindowFlags::NONE
    }
}

/// Child flags
bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct ChildFlags: u32 {
        /// None
        const NONE = 0;
        /// Border
        const BORDER = 1 << 0;
        /// Always use window padding
        const ALWAYS_USE_WINDOW_PADDING = 1 << 1;
        /// No resize
        const NO_RESIZE = 1 << 2;
        /// No move
        const NO_MOVE = 1 << 3;
        /// No scrollbar
        const NO_SCROLLBAR = 1 << 4;
        /// No scroll with mouse
        const NO_SCROLL_WITH_MOUSE = 1 << 5;
        /// Auto resize X
        const AUTO_RESIZE_X = 1 << 6;
        /// Auto resize Y
        const AUTO_RESIZE_Y = 1 << 7;
        /// Always auto resize
        const ALWAYS_AUTO_RESIZE = ChildFlags::AUTO_RESIZE_X.bits() | ChildFlags::AUTO_RESIZE_Y.bits();
        /// Menu bar
        const MENU_BAR = 1 << 8;
        /// Horizontal scrollbar
        const HORIZONTAL_SCROLLBAR = 1 << 9;
        /// Nav flat
        const NAV_FLAT = 1 << 10;
    }
}

impl Default for ChildFlags {
    fn default() -> Self {
        ChildFlags::NONE
    }
}

/// Item flags
bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct ItemFlags: u32 {
        /// None
        const NONE = 0;
        /// No tab stop
        const NO_TAB_STOP = 1 << 0;
        /// No nav
        const NO_NAV = 1 << 1;
        /// No nav default focus
        const NO_NAV_DEFAULT_FOCUS = 1 << 2;
        /// Disable
        const DISABLED = 1 << 3;
        /// No nav (legacy)
        const NO_NAV_LEGACY = 1 << 4;
    }
}

impl Default for ItemFlags {
    fn default() -> Self {
        ItemFlags::NONE
    }
}

/// Popup flags
bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct PopupFlags: u32 {
        /// None
        const NONE = 0;
        /// Mouse button left
        const MOUSE_BUTTON_LEFT = 1 << 0;
        /// Mouse button right
        const MOUSE_BUTTON_RIGHT = 1 << 1;
        /// Mouse button middle
        const MOUSE_BUTTON_MIDDLE = 1 << 2;
        /// Mouse button mask
        const MOUSE_BUTTON_MASK = PopupFlags::MOUSE_BUTTON_LEFT.bits() | PopupFlags::MOUSE_BUTTON_RIGHT.bits() | PopupFlags::MOUSE_BUTTON_MIDDLE.bits();
        /// Mouse button default
        const MOUSE_BUTTON_DEFAULT = 1 << 3;
        /// No open over existing popup
        const NO_OPEN_OVER_EXISTING_POPUP = 1 << 4;
        /// No open over items
        const NO_OPEN_OVER_ITEMS = 1 << 5;
        /// Any popup ID
        const ANY_POPUP_ID = 1 << 6;
        /// Any popup level
        const ANY_POPUP_LEVEL = 1 << 7;
        /// Any popup
        const ANY_POPUP = PopupFlags::ANY_POPUP_ID.bits() | PopupFlags::ANY_POPUP_LEVEL.bits();
    }
}

impl Default for PopupFlags {
    fn default() -> Self {
        PopupFlags::MOUSE_BUTTON_RIGHT
    }
}

/// Sort direction
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum SortDirection {
    /// Ascending
    Ascending = 0,
    /// Descending
    Descending = 1,
}

impl Default for SortDirection {
    fn default() -> Self {
        SortDirection::Ascending
    }
}

/// Data type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum DataType {
    /// Signed 8-bit integer
    S8 = 0,
    /// Unsigned 8-bit integer
    U8 = 1,
    /// Signed 16-bit integer
    S16 = 2,
    /// Unsigned 16-bit integer
    U16 = 3,
    /// Signed 32-bit integer
    S32 = 4,
    /// Unsigned 32-bit integer
    U32 = 5,
    /// Signed 64-bit integer
    S64 = 6,
    /// Unsigned 64-bit integer
    U64 = 7,
    /// 32-bit float
    Float = 8,
    /// 64-bit float
    Double = 9,
    /// Bool
    Bool = 10,
    /// Count
    Count = 11,
}

impl DataType {
    /// Get size in bytes
    pub fn size(self) -> usize {
        match self {
            DataType::S8 | DataType::U8 | DataType::Bool => 1,
            DataType::S16 | DataType::U16 => 2,
            DataType::S32 | DataType::U32 | DataType::Float => 4,
            DataType::S64 | DataType::U64 | DataType::Double => 8,
            _ => 0,
        }
    }

    /// Check if signed
    pub fn is_signed(self) -> bool {
        matches!(self, DataType::S8 | DataType::S16 | DataType::S32 | DataType::S64 | DataType::Float | DataType::Double)
    }

    /// Check if integer
    pub fn is_integer(self) -> bool {
        matches!(self, DataType::S8 | DataType::U8 | DataType::S16 | DataType::U16 | DataType::S32 | DataType::U32 | DataType::S64 | DataType::U64)
    }

    /// Check if float
    pub fn is_float(self) -> bool {
        matches!(self, DataType::Float | DataType::Double)
    }
}

impl Default for DataType {
    fn default() -> Self {
        DataType::Float
    }
}

/// Key codes (ImGuiKey)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum Key {
    /// None
    None = 0,
    /// Tab
    Tab = 0x20000001,
    /// Left arrow
    LeftArrow = 0x20000002,
    /// Right arrow
    RightArrow = 0x20000003,
    /// Up arrow
    UpArrow = 0x20000004,
    /// Down arrow
    DownArrow = 0x20000005,
    /// Page up
    PageUp = 0x20000006,
    /// Page down
    PageDown = 0x20000007,
    /// Home
    Home = 0x20000008,
    /// End
    End = 0x20000009,
    /// Insert
    Insert = 0x2000000A,
    /// Delete
    Delete = 0x2000000B,
    /// Backspace
    Backspace = 0x2000000C,
    /// Space
    Space = 0x2000000D,
    /// Enter
    Enter = 0x2000000E,
    /// Escape
    Escape = 0x2000000F,
    /// Left Ctrl
    LeftCtrl = 0x20000010,
    /// Left Shift
    LeftShift = 0x20000011,
    /// Left Alt
    LeftAlt = 0x20000012,
    /// Left Super
    LeftSuper = 0x20000013,
    /// Right Ctrl
    RightCtrl = 0x20000014,
    /// Right Shift
    RightShift = 0x20000015,
    /// Right Alt
    RightAlt = 0x20000016,
    /// Right Super
    RightSuper = 0x20000017,
    /// Menu
    Menu = 0x20000018,
    /// 0
    Key0 = 0x20000019,
    /// 1
    Key1 = 0x2000001A,
    /// 2
    Key2 = 0x2000001B,
    /// 3
    Key3 = 0x2000001C,
    /// 4
    Key4 = 0x2000001D,
    /// 5
    Key5 = 0x2000001E,
    /// 6
    Key6 = 0x2000001F,
    /// 7
    Key7 = 0x20000020,
    /// 8
    Key8 = 0x20000021,
    /// 9
    Key9 = 0x20000022,
    /// A
    A = 0x20000023,
    /// B
    B = 0x20000024,
    /// C
    C = 0x20000025,
    /// D
    D = 0x20000026,
    /// E
    E = 0x20000027,
    /// F
    F = 0x20000028,
    /// G
    G = 0x20000029,
    /// H
    H = 0x2000002A,
    /// I
    I = 0x2000002B,
    /// J
    J = 0x2000002C,
    /// K
    K = 0x2000002D,
    /// L
    L = 0x2000002E,
    /// M
    M = 0x2000002F,
    /// N
    N = 0x20000030,
    /// O
    O = 0x20000031,
    /// P
    P = 0x20000032,
    /// Q
    Q = 0x20000033,
    /// R
    R = 0x20000034,
    /// S
    S = 0x20000035,
    /// T
    T = 0x20000036,
    /// U
    U = 0x20000037,
    /// V
    V = 0x20000038,
    /// W
    W = 0x20000039,
    /// X
    X = 0x2000003A,
    /// Y
    Y = 0x2000003B,
    /// Z
    Z = 0x2000003C,
    /// F1
    F1 = 0x2000003D,
    /// F2
    F2 = 0x2000003E,
    /// F3
    F3 = 0x2000003F,
    /// F4
    F4 = 0x20000040,
    /// F5
    F5 = 0x20000041,
    /// F6
    F6 = 0x20000042,
    /// F7
    F7 = 0x20000043,
    /// F8
    F8 = 0x20000044,
    /// F9
    F9 = 0x20000045,
    /// F10
    F10 = 0x20000046,
    /// F11
    F11 = 0x20000047,
    /// F12
    F12 = 0x20000048,
    /// F13
    F13 = 0x20000049,
    /// F14
    F14 = 0x2000004A,
    /// F15
    F15 = 0x2000004B,
    /// F16
    F16 = 0x2000004C,
    /// F17
    F17 = 0x2000004D,
    /// F18
    F18 = 0x2000004E,
    /// F19
    F19 = 0x2000004F,
    /// F20
    F20 = 0x20000050,
    /// F21
    F21 = 0x20000051,
    /// F22
    F22 = 0x20000052,
    /// F23
    F23 = 0x20000053,
    /// F24
    F24 = 0x20000054,
    /// Apostrophe
    Apostrophe = 0x20000055,
    /// Comma
    Comma = 0x20000056,
    /// Minus
    Minus = 0x20000057,
    /// Period
    Period = 0x20000058,
    /// Slash
    Slash = 0x20000059,
    /// Semicolon
    Semicolon = 0x2000005A,
    /// Equal
    Equal = 0x2000005B,
    /// Left bracket
    LeftBracket = 0x2000005C,
    /// Backslash
    Backslash = 0x2000005D,
    /// Right bracket
    RightBracket = 0x2000005E,
    /// Grave accent
    GraveAccent = 0x2000005F,
    /// Caps Lock
    CapsLock = 0x20000060,
    /// Scroll Lock
    ScrollLock = 0x20000061,
    /// Num Lock
    NumLock = 0x20000062,
    /// Print Screen
    PrintScreen = 0x20000063,
    /// Pause
    Pause = 0x20000064,
    /// Keypad 0
    Keypad0 = 0x20000065,
    /// Keypad 1
    Keypad1 = 0x20000066,
    /// Keypad 2
    Keypad2 = 0x20000067,
    /// Keypad 3
    Keypad3 = 0x20000068,
    /// Keypad 4
    Keypad4 = 0x20000069,
    /// Keypad 5
    Keypad5 = 0x2000006A,
    /// Keypad 6
    Keypad6 = 0x2000006B,
    /// Keypad 7
    Keypad7 = 0x2000006C,
    /// Keypad 8
    Keypad8 = 0x2000006D,
    /// Keypad 9
    Keypad9 = 0x2000006E,
    /// Keypad decimal
    KeypadDecimal = 0x2000006F,
    /// Keypad divide
    KeypadDivide = 0x20000070,
    /// Keypad multiply
    KeypadMultiply = 0x20000071,
    /// Keypad subtract
    KeypadSubtract = 0x20000072,
    /// Keypad add
    KeypadAdd = 0x20000073,
    /// Keypad enter
    KeypadEnter = 0x20000074,
    /// Keypad equal
    KeypadEqual = 0x20000075,
    /// Gamepad start
    GamepadStart = 0x20000076,
    /// Gamepad back
    GamepadBack = 0x20000077,
    /// Gamepad face left
    GamepadFaceLeft = 0x20000078,
    /// Gamepad face right
    GamepadFaceRight = 0x20000079,
    /// Gamepad face up
    GamepadFaceUp = 0x2000007A,
    /// Gamepad face down
    GamepadFaceDown = 0x2000007B,
    /// Gamepad D-pad left
    GamepadDpadLeft = 0x2000007C,
    /// Gamepad D-pad right
    GamepadDpadRight = 0x2000007D,
    /// Gamepad D-pad up
    GamepadDpadUp = 0x2000007E,
    /// Gamepad D-pad down
    GamepadDpadDown = 0x2000007F,
    /// Gamepad L1
    GamepadL1 = 0x20000080,
    /// Gamepad R1
    GamepadR1 = 0x20000081,
    /// Gamepad L2
    GamepadL2 = 0x20000082,
    /// Gamepad R2
    GamepadR2 = 0x20000083,
    /// Gamepad L3
    GamepadL3 = 0x20000084,
    /// Gamepad R3
    GamepadR3 = 0x20000085,
    /// Gamepad L-stick left
    GamepadLStickLeft = 0x20000086,
    /// Gamepad L-stick right
    GamepadLStickRight = 0x20000087,
    /// Gamepad L-stick up
    GamepadLStickUp = 0x20000088,
    /// Gamepad L-stick down
    GamepadLStickDown = 0x20000089,
    /// Gamepad R-stick left
    GamepadRStickLeft = 0x2000008A,
    /// Gamepad R-stick right
    GamepadRStickRight = 0x2000008B,
    /// Gamepad R-stick up
    GamepadRStickUp = 0x2000008C,
    /// Gamepad R-stick down
    GamepadRStickDown = 0x2000008D,
    /// Mouse left
    MouseLeft = 0x2000008E,
    /// Mouse right
    MouseRight = 0x2000008F,
    /// Mouse middle
    MouseMiddle = 0x20000090,
    /// Mouse X1
    MouseX1 = 0x20000091,
    /// Mouse X2
    MouseX2 = 0x20000092,
    /// Mouse wheel X
    MouseWheelX = 0x20000093,
    /// Mouse wheel Y
    MouseWheelY = 0x20000094,
    /// Count
    Count = 0x20000095,
}

impl Key {
    /// Check if this is a keyboard key
    pub fn is_keyboard(self) -> bool {
        let v = self as u32;
        v >= 0x20000001 && v < 0x2000008E
    }

    /// Check if this is a gamepad key
    pub fn is_gamepad(self) -> bool {
        let v = self as u32;
        v >= 0x20000076 && v < 0x2000008E
    }

    /// Check if this is a mouse key
    pub fn is_mouse(self) -> bool {
        let v = self as u32;
        v >= 0x2000008E && v < 0x20000095
    }

    /// Get key name
    pub fn name(self) -> &'static str {
        match self {
            Key::None => "None",
            Key::Tab => "Tab",
            Key::LeftArrow => "LeftArrow",
            Key::RightArrow => "RightArrow",
            Key::UpArrow => "UpArrow",
            Key::DownArrow => "DownArrow",
            Key::PageUp => "PageUp",
            Key::PageDown => "PageDown",
            Key::Home => "Home",
            Key::End => "End",
            Key::Insert => "Insert",
            Key::Delete => "Delete",
            Key::Backspace => "Backspace",
            Key::Space => "Space",
            Key::Enter => "Enter",
            Key::Escape => "Escape",
            Key::LeftCtrl => "LeftCtrl",
            Key::LeftShift => "LeftShift",
            Key::LeftAlt => "LeftAlt",
            Key::LeftSuper => "LeftSuper",
            Key::RightCtrl => "RightCtrl",
            Key::RightShift => "RightShift",
            Key::RightAlt => "RightAlt",
            Key::RightSuper => "RightSuper",
            Key::Menu => "Menu",
            Key::Key0 => "0",
            Key::Key1 => "1",
            Key::Key2 => "2",
            Key::Key3 => "3",
            Key::Key4 => "4",
            Key::Key5 => "5",
            Key::Key6 => "6",
            Key::Key7 => "7",
            Key::Key8 => "8",
            Key::Key9 => "9",
            Key::A => "A",
            Key::B => "B",
            Key::C => "C",
            Key::D => "D",
            Key::E => "E",
            Key::F => "F",
            Key::G => "G",
            Key::H => "H",
            Key::I => "I",
            Key::J => "J",
            Key::K => "K",
            Key::L => "L",
            Key::M => "M",
            Key::N => "N",
            Key::O => "O",
            Key::P => "P",
            Key::Q => "Q",
            Key::R => "R",
            Key::S => "S",
            Key::T => "T",
            Key::U => "U",
            Key::V => "V",
            Key::W => "W",
            Key::X => "X",
            Key::Y => "Y",
            Key::Z => "Z",
            Key::F1 => "F1",
            Key::F2 => "F2",
            Key::F3 => "F3",
            Key::F4 => "F4",
            Key::F5 => "F5",
            Key::F6 => "F6",
            Key::F7 => "F7",
            Key::F8 => "F8",
            Key::F9 => "F9",
            Key::F10 => "F10",
            Key::F11 => "F11",
            Key::F12 => "F12",
            Key::F13 => "F13",
            Key::F14 => "F14",
            Key::F15 => "F15",
            Key::F16 => "F16",
            Key::F17 => "F17",
            Key::F18 => "F18",
            Key::F19 => "F19",
            Key::F20 => "F20",
            Key::F21 => "F21",
            Key::F22 => "F22",
            Key::F23 => "F23",
            Key::F24 => "F24",
            Key::Apostrophe => "Apostrophe",
            Key::Comma => "Comma",
            Key::Minus => "Minus",
            Key::Period => "Period",
            Key::Slash => "Slash",
            Key::Semicolon => "Semicolon",
            Key::Equal => "Equal",
            Key::LeftBracket => "LeftBracket",
            Key::Backslash => "Backslash",
            Key::RightBracket => "RightBracket",
            Key::GraveAccent => "GraveAccent",
            Key::CapsLock => "CapsLock",
            Key::ScrollLock => "ScrollLock",
            Key::NumLock => "NumLock",
            Key::PrintScreen => "PrintScreen",
            Key::Pause => "Pause",
            Key::Keypad0 => "Keypad0",
            Key::Keypad1 => "Keypad1",
            Key::Keypad2 => "Keypad2",
            Key::Keypad3 => "Keypad3",
            Key::Keypad4 => "Keypad4",
            Key::Keypad5 => "Keypad5",
            Key::Keypad6 => "Keypad6",
            Key::Keypad7 => "Keypad7",
            Key::Keypad8 => "Keypad8",
            Key::Keypad9 => "Keypad9",
            Key::KeypadDecimal => "KeypadDecimal",
            Key::KeypadDivide => "KeypadDivide",
            Key::KeypadMultiply => "KeypadMultiply",
            Key::KeypadSubtract => "KeypadSubtract",
            Key::KeypadAdd => "KeypadAdd",
            Key::KeypadEnter => "KeypadEnter",
            Key::KeypadEqual => "KeypadEqual",
            Key::GamepadStart => "GamepadStart",
            Key::GamepadBack => "GamepadBack",
            Key::GamepadFaceLeft => "GamepadFaceLeft",
            Key::GamepadFaceRight => "GamepadFaceRight",
            Key::GamepadFaceUp => "GamepadFaceUp",
            Key::GamepadFaceDown => "GamepadFaceDown",
            Key::GamepadDpadLeft => "GamepadDpadLeft",
            Key::GamepadDpadRight => "GamepadDpadRight",
            Key::GamepadDpadUp => "GamepadDpadUp",
            Key::GamepadDpadDown => "GamepadDpadDown",
            Key::GamepadL1 => "GamepadL1",
            Key::GamepadR1 => "GamepadR1",
            Key::GamepadL2 => "GamepadL2",
            Key::GamepadR2 => "GamepadR2",
            Key::GamepadL3 => "GamepadL3",
            Key::GamepadR3 => "GamepadR3",
            Key::GamepadLStickLeft => "GamepadLStickLeft",
            Key::GamepadLStickRight => "GamepadLStickRight",
            Key::GamepadLStickUp => "GamepadLStickUp",
            Key::GamepadLStickDown => "GamepadLStickDown",
            Key::GamepadRStickLeft => "GamepadRStickLeft",
            Key::GamepadRStickRight => "GamepadRStickRight",
            Key::GamepadRStickUp => "GamepadRStickUp",
            Key::GamepadRStickDown => "GamepadRStickDown",
            Key::MouseLeft => "MouseLeft",
            Key::MouseRight => "MouseRight",
            Key::MouseMiddle => "MouseMiddle",
            Key::MouseX1 => "MouseX1",
            Key::MouseX2 => "MouseX2",
            Key::MouseWheelX => "MouseWheelX",
            Key::MouseWheelY => "MouseWheelY",
            Key::Count => "Count",
        }
    }
}

impl Default for Key {
    fn default() -> Self {
        Key::None
    }
}

/// Mouse button
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum MouseButton {
    /// Left button
    Left = 0,
    /// Right button
    Right = 1,
    /// Middle button
    Middle = 2,
    /// X1 button
    X1 = 3,
    /// X2 button
    X2 = 4,
    /// Count
    Count = 5,
}

impl Default for MouseButton {
    fn default() -> Self {
        MouseButton::Left
    }
}

/// Mouse cursor
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum MouseCursor {
    /// None
    None = -1,
    /// Arrow
    Arrow = 0,
    /// Text input
    TextInput = 1,
    /// Resize all
    ResizeAll = 2,
    /// Resize NS
    ResizeNS = 3,
    /// Resize EW
    ResizeEW = 4,
    /// Resize NESW
    ResizeNESW = 5,
    /// Resize NWSE
    ResizeNWSE = 6,
    /// Hand
    Hand = 7,
    /// Not allowed
    NotAllowed = 8,
    /// Count
    Count = 9,
}

impl Default for MouseCursor {
    fn default() -> Self {
        MouseCursor::Arrow
    }
}

/// Direction
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum Dir {
    /// None
    None = -1,
    /// Left
    Left = 0,
    /// Right
    Right = 1,
    /// Up
    Up = 2,
    /// Down
    Down = 3,
    /// Count
    Count = 4,
}

impl Default for Dir {
    fn default() -> Self {
        Dir::None
    }
}

/// Condition for setting values
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum Condition {
    /// Always
    Always = 1 << 0,
    /// Once
    Once = 1 << 1,
    /// First use ever
    FirstUseEver = 1 << 2,
    /// Appearing
    Appearing = 1 << 3,
}

impl Default for Condition {
    fn default() -> Self {
        Condition::Always
    }
}

/// Key modifier flags (re-exported from io module for convenience)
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

/// Window class for docking
#[derive(Debug, Clone, Default)]
pub struct WindowClass {
    pub class_id: u32,
    pub parent_viewport_id: u32,
    pub viewport_flags_override_set: ViewportFlags,
    pub viewport_flags_override_clear: ViewportFlags,
    pub tab_item_flags_override_set: TabItemFlags,
    pub dock_node_flags_override_set: DockNodeFlags,
    pub dock_node_flags_override_clear: DockNodeFlags,
    pub dock_always_tab_bar: bool,
    pub dock_is_explicitly_requested: bool,
}

/// Dock node state
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(u32)]
pub enum DockNodeState {
    #[default]
    Unknown = 0,
    HostWindowHiddenBecauseSingleWindow = 1,
    HostWindowHiddenBecauseWindowsAreMinimized = 2,
    HostWindowVisible = 3,
}

/// Viewport platform monitor
#[derive(Debug, Clone, Default)]
pub struct ViewportPlatformMonitor {
    pub main_pos: crate::math::Vec2,
    pub main_size: crate::math::Vec2,
    pub work_pos: crate::math::Vec2,
    pub work_size: crate::math::Vec2,
    pub dpi_scale: f32,
}

/// Drag drop source flags
bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct DragDropSourceFlags: u32 {
        const NONE = 0;
        const NO_PREVIEW_TOOLTIP = 1 << 0;
        const NO_DISABLE_HOVER = 1 << 1;
        const NO_HOLD_TO_OPEN_OTHERS = 1 << 2;
        const ALLOW_NULL_ID = 1 << 3;
        const EXTERN = 1 << 4;
        const AUTO_EXPIRE_PAYLOAD = 1 << 5;
    }
}

impl Default for DragDropSourceFlags {
    fn default() -> Self {
        DragDropSourceFlags::NONE
    }
}

/// Drag drop accept flags
bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct DragDropAcceptFlags: u32 {
        const NONE = 0;
        const BEFORE_DELIVERY = 1 << 0;
        const NO_DRAW_DEFAULT_RECT = 1 << 1;
        const NO_PREVIEW_TOOLTIP = 1 << 2;
        const PEEK_ONLY = 1 << 3;
    }
}

impl Default for DragDropAcceptFlags {
    fn default() -> Self {
        DragDropAcceptFlags::NONE
    }
}

/// Table flags
bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct TableFlags: u32 {
        const NONE = 0;
        const RESIZABLE = 1 << 0;
        const REORDERABLE = 1 << 1;
        const HIDEABLE = 1 << 2;
        const SORTABLE = 1 << 3;
        const NO_SAVED_SETTINGS = 1 << 4;
        const CONTEXT_MENU_IN_BODY = 1 << 5;
        const ROW_BG = 1 << 6;
        const BORDERS_INNER_H = 1 << 7;
        const BORDERS_OUTER_H = 1 << 8;
        const BORDERS_INNER_V = 1 << 9;
        const BORDERS_OUTER_V = 1 << 10;
        const BORDERS_H = TableFlags::BORDERS_INNER_H.bits() | TableFlags::BORDERS_OUTER_H.bits();
        const BORDERS_V = TableFlags::BORDERS_INNER_V.bits() | TableFlags::BORDERS_OUTER_V.bits();
        const BORDERS_INNER = TableFlags::BORDERS_INNER_H.bits() | TableFlags::BORDERS_INNER_V.bits();
        const BORDERS_OUTER = TableFlags::BORDERS_OUTER_H.bits() | TableFlags::BORDERS_OUTER_V.bits();
        const BORDERS = TableFlags::BORDERS_INNER.bits() | TableFlags::BORDERS_OUTER.bits();
        const NO_BORDERS_IN_BODY = 1 << 11;
        const NO_BORDERS_IN_BODY_UNTIL_RESIZE = 1 << 12;
        const SIZING_FIXED_FIT = 1 << 13;
        const SIZING_FIXED_SAME = 2 << 13;
        const SIZING_STRETCH_PROP = 3 << 13;
        const SIZING_STRETCH_SAME = 4 << 13;
        const NO_HOST_EXTEND_X = 1 << 16;
        const NO_HOST_EXTEND_Y = 1 << 17;
        const NO_KEEP_COLUMNS_VISIBLE = 1 << 18;
        const PRECISE_WIDTHS = 1 << 19;
        const NO_CLIP = 1 << 20;
        const PAD_OUTER_X = 1 << 21;
        const NO_PAD_OUTER_X = 1 << 22;
        const NO_PAD_INNER_X = 1 << 23;
        const SCROLL_X = 1 << 24;
        const SCROLL_Y = 1 << 25;
        const SORT_MULTI = 1 << 26;
        const SORT_TRISTATE = 1 << 27;
        const HIGHLIGHT_HOVERED_COLUMN = 1 << 28;
    }
}

impl Default for TableFlags {
    fn default() -> Self {
        TableFlags::NONE
    }
}

/// Table column flags
bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct TableColumnFlags: u32 {
        const NONE = 0;
        const DISABLED = 1 << 0;
        const DEFAULT_HIDE = 1 << 1;
        const DEFAULT_SORT = 1 << 2;
        const WIDTH_STRETCH = 1 << 3;
        const WIDTH_FIXED = 1 << 4;
        const NO_RESIZE = 1 << 5;
        const NO_REORDER = 1 << 6;
        const NO_HIDE = 1 << 7;
        const NO_CLIP = 1 << 8;
        const NO_SORT = 1 << 9;
        const NO_SORT_ASCENDING = 1 << 10;
        const NO_SORT_DESCENDING = 1 << 11;
        const NO_HEADER_LABEL = 1 << 12;
        const NO_HEADER_WIDTH = 1 << 13;
        const PREFER_SORT_ASCENDING = 1 << 14;
        const PREFER_SORT_DESCENDING = 1 << 15;
        const INDENT_ENABLE = 1 << 16;
        const INDENT_DISABLE = 1 << 17;
        const IS_ENABLED = 1 << 18;
        const IS_VISIBLE = 1 << 19;
        const IS_SORTED = 1 << 20;
        const IS_HOVERED = 1 << 21;
        const WIDTH_MASK = TableColumnFlags::WIDTH_STRETCH.bits() | TableColumnFlags::WIDTH_FIXED.bits();
        const INDENT_MASK = TableColumnFlags::INDENT_ENABLE.bits() | TableColumnFlags::INDENT_DISABLE.bits();
        const STATUS_MASK = TableColumnFlags::IS_ENABLED.bits() | TableColumnFlags::IS_VISIBLE.bits() | TableColumnFlags::IS_SORTED.bits() | TableColumnFlags::IS_HOVERED.bits();
        const NO_DIRECT_RESIZE = 1 << 22;
    }
}

impl Default for TableColumnFlags {
    fn default() -> Self {
        TableColumnFlags::NONE
    }
}

/// Table row flags
bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct TableRowFlags: u32 {
        const NONE = 0;
        const HEADERS = 1 << 0;
    }
}

impl Default for TableRowFlags {
    fn default() -> Self {
        TableRowFlags::NONE
    }
}

/// Table background target
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum TableBgTarget {
    None = 0,
    RowBg0 = 1,
    RowBg1 = 2,
    CellBg = 3,
}

/// Color picker flags
bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct ColorPickerFlags: u32 {
        const NONE = 0;
    }
}

impl Default for ColorPickerFlags {
    fn default() -> Self {
        ColorPickerFlags::NONE
    }
}

/// Plot flags
bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct PlotFlags: u32 {
        const NONE = 0;
    }
}

impl Default for PlotFlags {
    fn default() -> Self {
        PlotFlags::NONE
    }
}

/// Plot axis flags
bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct PlotAxisFlags: u32 {
        const NONE = 0;
    }
}

impl Default for PlotAxisFlags {
    fn default() -> Self {
        PlotAxisFlags::NONE
    }
}

/// Menu flags
bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct MenuFlags: u32 {
        const NONE = 0;
    }
}

impl Default for MenuFlags {
    fn default() -> Self {
        MenuFlags::NONE
    }
}

/// Tooltip flags
bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct TooltipFlags: u32 {
        const NONE = 0;
    }
}

impl Default for TooltipFlags {
    fn default() -> Self {
        TooltipFlags::NONE
    }
}

/// Dock slot flags
bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct DockSlotFlags: u32 {
        const NONE = 0;
    }
}

impl Default for DockSlotFlags {
    fn default() -> Self {
        DockSlotFlags::NONE
    }
}