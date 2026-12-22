//! Low-level FFI bindings for Dear ImRust
//!
//! This crate provides C-compatible bindings for the Dear ImRust library,
//! allowing it to be used from C/C++ and other languages with C FFI support.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]

use std::os::raw::{c_char, c_float, c_int, c_uint, c_uchar, c_ushort, c_void};

/// Opaque context pointer
pub type ImGuiContext = c_void;

/// Opaque draw list pointer
pub type ImDrawList = c_void;

/// Opaque draw data pointer
pub type ImDrawData = c_void;

/// Opaque font atlas pointer
pub type ImFontAtlas = c_void;

/// Opaque font pointer
pub type ImFont = c_void;

/// Opaque IO pointer
pub type ImGuiIO = c_void;

/// Opaque style pointer
pub type ImGuiStyle = c_void;

/// Opaque window pointer
pub type ImGuiWindow = c_void;

/// Opaque viewport pointer
pub type ImGuiViewport = c_void;

/// Opaque dock context pointer
pub type ImGuiDockContext = c_void;

/// Vector 2
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct ImVec2 {
    pub x: c_float,
    pub y: c_float,
}

impl ImVec2 {
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}

/// Vector 4
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct ImVec4 {
    pub x: c_float,
    pub y: c_float,
    pub z: c_float,
    pub w: c_float,
}

impl ImVec4 {
    pub fn new(x: f32, y: f32, z: f32, w: f32) -> Self {
        Self { x, y, z, w }
    }
}

/// Rectangle
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct ImRect {
    pub min: ImVec2,
    pub max: ImVec2,
}

/// Draw vertex
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct ImDrawVert {
    pub pos: ImVec2,
    pub uv: ImVec2,
    pub col: ImVec4,
}

/// Draw index
pub type ImDrawIdx = u16;

/// Draw command
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct ImDrawCmd {
    pub elem_count: c_uint,
    pub clip_rect: ImVec4,
    pub texture_id: *mut c_void,
    pub user_callback: Option<unsafe extern "C" fn(*mut ImDrawList, *const ImDrawCmd)>,
    pub user_callback_data: *mut c_void,
}

/// Draw flags
pub type ImDrawFlags = c_int;

/// Draw list flags
pub type ImDrawListFlags = c_int;

/// Config flags
pub type ImGuiConfigFlags = c_int;

/// Backend flags
pub type ImGuiBackendFlags = c_int;

/// Window flags
pub type ImGuiWindowFlags = c_int;

/// Child flags
pub type ImGuiChildFlags = c_int;

/// Item flags
pub type ImGuiItemFlags = c_int;

/// Input text flags
pub type ImGuiInputTextFlags = c_int;

/// Tree node flags
pub type ImGuiTreeNodeFlags = c_int;

/// Selectable flags
pub type ImGuiSelectableFlags = c_int;

/// Combo flags
pub type ImGuiComboFlags = c_int;

/// Tab bar flags
pub type ImGuiTabBarFlags = c_int;

/// Tab item flags
pub type ImGuiTabItemFlags = c_int;

/// Focused flags
pub type ImGuiFocusedFlags = c_int;

/// Hovered flags
pub type ImGuiHoveredFlags = c_int;

/// Dock node flags
pub type ImGuiDockNodeFlags = c_int;

/// Drag drop flags
pub type ImGuiDragDropFlags = c_int;

/// Viewport flags
pub type ImGuiViewportFlags = c_int;

/// Color edit flags
pub type ImGuiColorEditFlags = c_int;

/// Slider flags
pub type ImGuiSliderFlags = c_int;

/// Style var
pub type ImGuiStyleVar = c_int;

/// Style color
pub type ImGuiCol = c_int;

/// Key
pub type ImGuiKey = c_int;

/// Mouse button
pub type ImGuiMouseButton = c_int;

/// Mouse cursor
pub type ImGuiMouseCursor = c_int;

/// Direction
pub type ImGuiDir = c_int;

/// Sort direction
pub type ImGuiSortDirection = c_int;

/// Data type
pub type ImGuiDataType = c_int;

/// Condition
pub type ImGuiCond = c_int;

/// Key chord
pub type ImGuiKeyChord = c_uint;

/// Key owner data
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct ImGuiKeyOwnerData {
    pub owner_id: c_uint,
    pub lock_this_frame: bool,
    pub lock_until_release: bool,
}

/// Input text callback data
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct ImGuiInputTextCallbackData {
    pub event_flag: ImGuiInputTextFlags,
    pub flags: ImGuiInputTextFlags,
    pub user_data: *mut c_void,
    pub event_char: c_uint,
    pub event_key: ImGuiKey,
    pub buf: *mut c_char,
    pub buf_text_len: c_int,
    pub buf_size: c_int,
    pub buf_dirty: bool,
    pub cursor_pos: c_int,
    pub selection_start: c_int,
    pub selection_end: c_int,
}

/// Size callback data
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct ImGuiSizeCallbackData {
    pub user_data: *mut c_void,
    pub pos: ImVec2,
    pub current_size: ImVec2,
    pub desired_size: ImVec2,
}

/// Window class
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct ImGuiWindowClass {
    pub class_id: c_uint,
    pub parent_viewport_id: c_uint,
    pub viewport_flags_override_set: ImGuiViewportFlags,
    pub viewport_flags_override_clear: ImGuiViewportFlags,
    pub tab_item_flags_override_set: ImGuiTabItemFlags,
    pub tab_item_flags_override_clear: ImGuiTabItemFlags,
    pub dock_node_flags_override_set: ImGuiDockNodeFlags,
    pub dock_node_flags_override_clear: ImGuiDockNodeFlags,
    pub dock_always_tab_bar: bool,
    pub dock_node_flags_override_set_cond: ImGuiCond,
    pub dock_node_flags_override_clear_cond: ImGuiCond,
}

/// Platform IME data
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct ImGuiPlatformImeData {
    pub want_visible: bool,
    pub input_pos: ImVec2,
    pub input_line_height: c_float,
}

/// Context hook
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct ImGuiContextHook {
    pub hook_id: c_uint,
    pub hook_type: ImGuiContextHookType,
    pub owner: *mut c_void,
    pub callback: Option<unsafe extern "C" fn(*const ImGuiContext, ImGuiContextHookType)>,
    pub user_data: *mut c_void,
}

/// Context hook type
pub type ImGuiContextHookType = c_int;

/// Memory alloc info
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct ImGuiMemAllocInfo {
    pub total_allocated: usize,
    pub total_freed: usize,
    pub current_allocated: usize,
    pub allocation_count: usize,
}

/// Function pointers for memory allocation
pub type ImGuiMemAllocFunc = Option<unsafe extern "C" fn(size: usize, user_data: *mut c_void) -> *mut c_void>;
pub type ImGuiMemFreeFunc = Option<unsafe extern "C" fn(ptr: *mut c_void, size: usize, user_data: *mut c_void)>;

// ========================================================================
// Context Functions
// ========================================================================

#[link(name = "imgui_core")]
extern "C" {
    /// Create a new ImGui context
    pub fn igCreateContext(shared_font_atlas: *mut ImFontAtlas) -> *mut ImGuiContext;

    /// Destroy an ImGui context
    pub fn igDestroyContext(ctx: *mut ImGuiContext);

    /// Get current context
    pub fn igGetCurrentContext() -> *mut ImGuiContext;

    /// Set current context
    pub fn igSetCurrentContext(ctx: *mut ImGuiContext);

    /// Create new frame
    pub fn igNewFrame();

    /// End frame
    pub fn igEndFrame();

    /// Render and get draw data
    pub fn igRender() -> *mut ImDrawData;

    /// Get IO
    pub fn igGetIO() -> *mut ImGuiIO;

    /// Get style
    pub fn igGetStyle() -> *mut ImGuiStyle;

    /// Get font atlas
    pub fn igGetFontAtlas() -> *mut ImFontAtlas;
}

// ========================================================================
// Window Functions
// ========================================================================

extern "C" {
    /// Begin window
    pub fn igBegin(name: *const c_char, p_open: *mut bool, flags: ImGuiWindowFlags) -> bool;

    /// End window
    pub fn igEnd();

    /// Begin child window
    pub fn igBeginChild(str_id: *const c_char, size: ImVec2, flags: ImGuiChildFlags, window_flags: ImGuiWindowFlags) -> bool;

    /// Begin child window with ID
    pub fn igBeginChildID(id: c_uint, size: ImVec2, flags: ImGuiChildFlags, window_flags: ImGuiWindowFlags) -> bool;

    /// End child window
    pub fn igEndChild();

    /// Set next window position
    pub fn igSetNextWindowPos(pos: ImVec2, cond: ImGuiCond, pivot: ImVec2);

    /// Set next window size
    pub fn igSetNextWindowSize(size: ImVec2, cond: ImGuiCond);

    /// Set next window content size
    pub fn igSetNextWindowContentSize(size: ImVec2);

    /// Set next window collapsed
    pub fn igSetNextWindowCollapsed(collapsed: bool, cond: ImGuiCond);

    /// Set next window focus
    pub fn igSetNextWindowFocus(cond: ImGuiCond);

    /// Set next window background alpha
    pub fn igSetNextWindowBgAlpha(alpha: c_float, cond: ImGuiCond);

    /// Set next window viewport
    pub fn igSetNextWindowViewport(viewport_id: c_uint, cond: ImGuiCond);

    /// Set next window dock ID
    pub fn igSetNextWindowDockID(dock_id: c_uint, cond: ImGuiCond);

    /// Set next window class
    pub fn igSetNextWindowClass(window_class: *const ImGuiWindowClass, cond: ImGuiCond);
}

// ========================================================================
// Widget Functions
// ========================================================================

extern "C" {
    /// Button
    pub fn igButton(label: *const c_char, size: ImVec2) -> bool;

    /// Small button
    pub fn igSmallButton(label: *const c_char) -> bool;

    /// Invisible button
    pub fn igInvisibleButton(str_id: *const c_char, size: ImVec2) -> bool;

    /// Arrow button
    pub fn igArrowButton(str_id: *const c_char, dir: ImGuiDir) -> bool;

    /// Image button
    pub fn igImageButton(str_id: *const c_char, texture_id: *mut c_void, size: ImVec2, uv0: ImVec2, uv1: ImVec2, frame_padding: c_int, bg_col: ImVec4, tint_col: ImVec4) -> bool;

    /// Checkbox
    pub fn igCheckbox(label: *const c_char, v: *mut bool) -> bool;

    /// Radio button
    pub fn igRadioButton(label: *const c_char, active: bool) -> bool;

    /// Radio button with value
    pub fn igRadioButtonBool(label: *const c_char, v: *mut bool, v_button: bool) -> bool;

    /// Input text
    pub fn igInputText(label: *const c_char, buf: *mut c_char, buf_size: c_uint, flags: ImGuiInputTextFlags, callback: Option<unsafe extern "C" fn(*mut ImGuiInputTextCallbackData) -> c_int>, user_data: *mut c_void) -> bool;

    /// Input text multiline
    pub fn igInputTextMultiline(label: *const c_char, buf: *mut c_char, buf_size: c_uint, size: ImVec2, flags: ImGuiInputTextFlags, callback: Option<unsafe extern "C" fn(*mut ImGuiInputTextCallbackData) -> c_int>, user_data: *mut c_void) -> bool;

    /// Input float
    pub fn igInputFloat(label: *const c_char, v: *mut c_float, step: c_float, step_fast: c_float, format: *const c_char, flags: ImGuiInputTextFlags) -> bool;

    /// Input int
    pub fn igInputInt(label: *const c_char, v: *mut c_int, step: c_int, step_fast: c_int, flags: ImGuiInputTextFlags) -> bool;

    /// Drag float
    pub fn igDragFloat(label: *const c_char, v: *mut c_float, speed: c_float, min: c_float, max: c_float, format: *const c_char, flags: ImGuiSliderFlags) -> bool;

    /// Drag int
    pub fn igDragInt(label: *const c_char, v: *mut c_int, speed: c_float, min: c_int, max: c_int, flags: ImGuiSliderFlags) -> bool;

    /// Slider float
    pub fn igSliderFloat(label: *const c_char, v: *mut c_float, min: c_float, max: c_float, format: *const c_char, flags: ImGuiSliderFlags) -> bool;

    /// Slider int
    pub fn igSliderInt(label: *const c_char, v: *mut c_int, min: c_int, max: c_int, format: *const c_char, flags: ImGuiSliderFlags) -> bool;

    /// VSlider float
    pub fn igVSliderFloat(label: *const c_char, size: ImVec2, v: *mut c_float, min: c_float, max: c_float, format: *const c_char, flags: ImGuiSliderFlags) -> bool;

    /// VSlider int
    pub fn igVSliderInt(label: *const c_char, size: ImVec2, v: *mut c_int, min: c_int, max: c_int, format: *const c_char, flags: ImGuiSliderFlags) -> bool;

    /// Combo
    pub fn igCombo(label: *const c_char, current_item: *mut c_int, items: *const *const c_char, items_count: c_int, popup_max_height_in_items: c_int) -> bool;

    /// List box
    pub fn igListBox(label: *const c_char, current_item: *mut c_int, items: *const *const c_char, items_count: c_int, height_in_items: c_int) -> bool;

    /// Selectable
    pub fn igSelectable(label: *const c_char, selected: bool, flags: ImGuiSelectableFlags, size: ImVec2) -> bool;

    /// Tree node
    pub fn igTreeNode(label: *const c_char) -> bool;

    /// Tree node with flags
    pub fn igTreeNodeEx(label: *const c_char, flags: ImGuiTreeNodeFlags) -> bool;

    /// Tree push
    pub fn igTreePush(str_id: *const c_char);

    /// Tree pop
    pub fn igTreePop();

    /// Collapsing header
    pub fn igCollapsingHeader(label: *const c_char, flags: ImGuiTreeNodeFlags) -> bool;

    /// Set next item open
    pub fn igSetNextItemOpen(is_open: bool, cond: ImGuiCond);
}

// ========================================================================
// Tab Functions
// ========================================================================

extern "C" {
    /// Begin tab bar
    pub fn igBeginTabBar(str_id: *const c_char, flags: ImGuiTabBarFlags) -> bool;

    /// End tab bar
    pub fn igEndTabBar();

    /// Begin tab item
    pub fn igBeginTabItem(label: *const c_char, p_open: *mut bool, flags: ImGuiTabItemFlags) -> bool;

    /// End tab item
    pub fn igEndTabItem();

    /// Set tab item closed
    pub fn igSetTabItemClosed(str_id: *const c_char);
}

// ========================================================================
// Menu Functions
// ========================================================================

extern "C" {
    /// Begin main menu bar
    pub fn igBeginMainMenuBar() -> bool;

    /// End main menu bar
    pub fn igEndMainMenuBar();

    /// Begin menu bar
    pub fn igBeginMenuBar() -> bool;

    /// End menu bar
    pub fn igEndMenuBar();

    /// Begin menu
    pub fn igBeginMenu(label: *const c_char, enabled: bool) -> bool;

    /// End menu
    pub fn igEndMenu();

    /// Menu item
    pub fn igMenuItem(label: *const c_char, shortcut: *const c_char, selected: bool, enabled: bool) -> bool;
}

// ========================================================================
// Text Functions
// ========================================================================

extern "C" {
    /// Text
    pub fn igText(fmt: *const c_char, ...);

    /// Text colored
    pub fn igTextColored(col: ImVec4, fmt: *const c_char, ...);

    /// Text disabled
    pub fn igTextDisabled(fmt: *const c_char, ...);

    /// Text wrapped
    pub fn igTextWrapped(fmt: *const c_char, ...);

    /// Label text
    pub fn igLabelText(label: *const c_char, value: *const c_char);

    /// Bullet text
    pub fn igBulletText(fmt: *const c_char, ...);

    /// Separator
    pub fn igSeparator();

    /// Separator text
    pub fn igSeparatorText(label: *const c_char);

    /// Spacing
    pub fn igSpacing();

    /// Dummy
    pub fn igDummy(size: ImVec2);

    /// Indent
    pub fn igIndent(indent_w: c_float);

    /// Unindent
    pub fn igUnindent(indent_w: c_float);

    /// New line
    pub fn igNewLine();

    /// Same line
    pub fn igSameLine(offset_from_start_x: c_float, spacing: c_float);

    /// Group
    pub fn igBeginGroup();

    /// End group
    pub fn igEndGroup();
}

// ========================================================================
// Tooltip Functions
// ========================================================================

extern "C" {
    /// Begin tooltip
    pub fn igBeginTooltip();

    /// End tooltip
    pub fn igEndTooltip();

    /// Set tooltip
    pub fn igSetTooltip(fmt: *const c_char, ...);
}

// ========================================================================
// Drag and Drop Functions
// ========================================================================

extern "C" {
    /// Begin drag drop source
    pub fn igBeginDragDropSource(flags: ImGuiDragDropFlags) -> bool;

    /// End drag drop source
    pub fn igEndDragDropSource();

    /// Set drag drop payload
    pub fn igSetDragDropPayload(type_: *const c_char, data: *const c_void, size: usize, cond: ImGuiCond) -> bool;

    /// Begin drag drop target
    pub fn igBeginDragDropTarget() -> bool;

    /// End drag drop target
    pub fn igEndDragDropTarget();

    /// Accept drag drop payload
    pub fn igAcceptDragDropPayload(type_: *const c_char, flags: ImGuiDragDropFlags) -> *const c_void;
}

// ========================================================================
// Color Functions
// ========================================================================

extern "C" {
    /// Color edit 3
    pub fn igColorEdit3(label: *const c_char, col: *mut c_float, flags: ImGuiColorEditFlags) -> bool;

    /// Color edit 4
    pub fn igColorEdit4(label: *const c_char, col: *mut c_float, flags: ImGuiColorEditFlags) -> bool;

    /// Color picker 3
    pub fn igColorPicker3(label: *const c_char, col: *mut c_float, flags: ImGuiColorEditFlags) -> bool;

    /// Color picker 4
    pub fn igColorPicker4(label: *const c_char, col: *mut c_float, flags: ImGuiColorEditFlags) -> bool;

    /// Color button
    pub fn igColorButton(desc_id: *const c_char, col: ImVec4, flags: ImGuiColorEditFlags, size: ImVec2) -> bool;
}

// ========================================================================
// Plot Functions
// ========================================================================

extern "C" {
    /// Progress bar
    pub fn igProgressBar(fraction: c_float, size: ImVec2, overlay: *const c_char);

    /// Plot lines
    pub fn igPlotLines(label: *const c_char, values: *const c_float, values_count: c_int, values_offset: c_int, overlay_text: *const c_char, scale_min: c_float, scale_max: c_float, graph_size: ImVec2, stride: c_int);

    /// Plot histogram
    pub fn igPlotHistogram(label: *const c_char, values: *const c_float, values_count: c_int, values_offset: c_int, overlay_text: *const c_char, scale_min: c_float, scale_max: c_float, graph_size: ImVec2, stride: c_int);
}

// ========================================================================
// Utility Functions
// ========================================================================

extern "C" {
    /// Get cursor screen pos
    pub fn igGetCursorScreenPos() -> ImVec2;

    /// Get cursor pos
    pub fn igGetCursorPos() -> ImVec2;

    /// Set cursor pos
    pub fn igSetCursorPos(pos: ImVec2);

    /// Get content region avail
    pub fn igGetContentRegionAvail() -> ImVec2;

    /// Get content region max
    pub fn igGetContentRegionMax() -> ImVec2;

    /// Get window pos
    pub fn igGetWindowPos() -> ImVec2;

    /// Get window size
    pub fn igGetWindowSize() -> ImVec2;

    /// Get window width
    pub fn igGetWindowWidth() -> c_float;

    /// Get window height
    pub fn igGetWindowHeight() -> c_float;

    /// Get text line height
    pub fn igGetTextLineHeight() -> c_float;

    /// Get text line height with spacing
    pub fn igGetTextLineHeightWithSpacing() -> c_float;

    /// Get frame height
    pub fn igGetFrameHeight() -> c_float;

    /// Get frame height with spacing
    pub fn igGetFrameHeightWithSpacing() -> c_float;

    /// Calc text size
    pub fn igCalcTextSize(text: *const c_char, text_end: *const c_char, hide_text_after_double_hash: bool, wrap_width: c_float) -> ImVec2;

    /// Get ID
    pub fn igGetID(str_id: *const c_char) -> c_uint;

    /// Get ID from pointer
    pub fn igGetIDPtr(ptr: *const c_void) -> c_uint;

    /// Push ID
    pub fn igPushID(str_id: *const c_char);

    /// Pop ID
    pub fn igPopID();

    /// Push item flag
    pub fn igPushItemFlag(flag: ImGuiItemFlags, enabled: bool);

    /// Pop item flag
    pub fn igPopItemFlag();

    /// Item size
    pub fn igItemSize(size: ImVec2);

    /// Item add
    pub fn igItemAdd(bb: ImRect, id: c_uint) -> bool;

    /// Is item hovered
    pub fn igIsItemHovered(flags: ImGuiHoveredFlags) -> bool;

    /// Is item active
    pub fn igIsItemActive() -> bool;

    /// Is item clicked
    pub fn igIsItemClicked(mouse_button: ImGuiMouseButton) -> bool;

    /// Is item visible
    pub fn igIsItemVisible() -> bool;

    /// Is item edited
    pub fn igIsItemEdited() -> bool;

    /// Is item activated
    pub fn igIsItemActivated() -> bool;

    /// Is item deactivated
    pub fn igIsItemDeactivated() -> bool;

    /// Is item toggled open
    pub fn igIsItemToggledOpen() -> bool;

    /// Is any item hovered
    pub fn igIsAnyItemHovered() -> bool;

    /// Is any item active
    pub fn igIsAnyItemActive() -> bool;

    /// Is any item focused
    pub fn igIsAnyItemFocused() -> bool;

    /// Get item rect min
    pub fn igGetItemRectMin() -> ImVec2;

    /// Get item rect max
    pub fn igGetItemRectMax() -> ImVec2;

    /// Get item rect size
    pub fn igGetItemRectSize() -> ImVec2;

    /// Push style color
    pub fn igPushStyleColor(idx: ImGuiCol, col: ImVec4);

    /// Pop style color
    pub fn igPopStyleColor(count: c_int);

    /// Push style var float
    pub fn igPushStyleVarFloat(idx: ImGuiStyleVar, val: c_float);

    /// Push style var vec2
    pub fn igPushStyleVarVec2(idx: ImGuiStyleVar, val: ImVec2);

    /// Pop style var
    pub fn igPopStyleVar(count: c_int);

    /// Push font
    pub fn igPushFont(font: *mut ImFont);

    /// Pop font
    pub fn igPopFont();

    /// Get font
    pub fn igGetFont() -> *mut ImFont;

    /// Get font size
    pub fn igGetFontSize() -> c_float;

    /// Get draw list
    pub fn igGetWindowDrawList() -> *mut ImDrawList;

    /// Get background draw list
    pub fn igGetBackgroundDrawList() -> *mut ImDrawList;

    /// Get foreground draw list
    pub fn igGetForegroundDrawList() -> *mut ImDrawList;
}

// ========================================================================
// Font Functions
// ========================================================================

extern "C" {
    /// Add font default
    pub fn igFontAtlasAddFontDefault(atlas: *mut ImFontAtlas) -> *mut ImFont;

    /// Add font from file TTF
    pub fn igFontAtlasAddFontFromFileTTF(atlas: *mut ImFontAtlas, filename: *const c_char, size_pixels: c_float, config: *const c_void, glyph_ranges: *const c_ushort) -> *mut ImFont;

    /// Add font from memory TTF
    pub fn igFontAtlasAddFontFromMemoryTTF(atlas: *mut ImFontAtlas, data: *mut c_void, size: c_int, size_pixels: c_float, config: *const c_void, glyph_ranges: *const c_ushort) -> *mut ImFont;

    /// Build font atlas
    pub fn igFontAtlasBuild(atlas: *mut ImFontAtlas) -> bool;

    /// Get tex data as RGBA32
    pub fn igFontAtlasGetTexDataAsRGBA32(atlas: *mut ImFontAtlas, out_pixels: *mut *mut c_uchar, out_width: *mut c_int, out_height: *mut c_int, out_bytes_per_pixel: *mut c_int) -> bool;

    /// Get tex data as Alpha8
    pub fn igFontAtlasGetTexDataAsAlpha8(atlas: *mut ImFontAtlas, out_pixels: *mut *mut c_uchar, out_width: *mut c_int, out_height: *mut c_int) -> bool;

    /// Set tex ID
    pub fn igFontAtlasSetTexID(atlas: *mut ImFontAtlas, id: *mut c_void);

    /// Get tex ID
    pub fn igFontAtlasGetTexID(atlas: *mut ImFontAtlas) -> *mut c_void;
}

// ========================================================================
// Draw List Functions
// ========================================================================

extern "C" {
    /// Add line
    pub fn igDrawListAddLine(draw_list: *mut ImDrawList, a: ImVec2, b: ImVec2, col: ImVec4, thickness: c_float);

    /// Add rect
    pub fn igDrawListAddRect(draw_list: *mut ImDrawList, a: ImVec2, b: ImVec2, col: ImVec4, rounding: c_float, flags: ImDrawFlags, thickness: c_float);

    /// Add rect filled
    pub fn igDrawListAddRectFilled(draw_list: *mut ImDrawList, a: ImVec2, b: ImVec2, col: ImVec4, rounding: c_float, flags: ImDrawFlags);

    /// Add triangle
    pub fn igDrawListAddTriangle(draw_list: *mut ImDrawList, a: ImVec2, b: ImVec2, c: ImVec2, col: ImVec4, thickness: c_float);

    /// Add triangle filled
    pub fn igDrawListAddTriangleFilled(draw_list: *mut ImDrawList, a: ImVec2, b: ImVec2, c: ImVec2, col: ImVec4);

    /// Add circle
    pub fn igDrawListAddCircle(draw_list: *mut ImDrawList, center: ImVec2, radius: c_float, col: ImVec4, num_segments: c_int, thickness: c_float);

    /// Add circle filled
    pub fn igDrawListAddCircleFilled(draw_list: *mut ImDrawList, center: ImVec2, radius: c_float, col: ImVec4, num_segments: c_int);

    /// Add text
    pub fn igDrawListAddText(draw_list: *mut ImDrawList, pos: ImVec2, col: ImVec4, text: *const c_char, text_end: *const c_char);

    /// Add image
    pub fn igDrawListAddImage(draw_list: *mut ImDrawList, texture_id: *mut c_void, a: ImVec2, b: ImVec2, uv0: ImVec2, uv1: ImVec2, col: ImVec4);
}

// ========================================================================
// Memory Functions
// ========================================================================

extern "C" {
    /// Set allocator
    pub fn igSetAllocator(alloc: ImGuiMemAllocFunc, free: ImGuiMemFreeFunc, user_data: *mut c_void);

    /// Get alloc info
    pub fn igGetMemAllocInfo() -> ImGuiMemAllocInfo;
}

// ========================================================================
// Constants
// ========================================================================

pub const IMGUI_VERSION: *const c_char = b"0.1.0\0".as_ptr() as *const c_char;
pub const IMGUI_VERSION_NUM: c_int = 10000;

/// Key constants
pub mod Key {
    use std::os::raw::c_int;
    pub const Tab: c_int = 0x20000001;
    pub const LeftArrow: c_int = 0x20000002;
    pub const RightArrow: c_int = 0x20000003;
    pub const UpArrow: c_int = 0x20000004;
    pub const DownArrow: c_int = 0x20000005;
    pub const PageUp: c_int = 0x20000006;
    pub const PageDown: c_int = 0x20000007;
    pub const Home: c_int = 0x20000008;
    pub const End: c_int = 0x20000009;
    pub const Insert: c_int = 0x2000000A;
    pub const Delete: c_int = 0x2000000B;
    pub const Backspace: c_int = 0x2000000C;
    pub const Space: c_int = 0x2000000D;
    pub const Enter: c_int = 0x2000000E;
    pub const Escape: c_int = 0x2000000F;
    pub const LeftCtrl: c_int = 0x20000010;
    pub const LeftShift: c_int = 0x20000011;
    pub const LeftAlt: c_int = 0x20000012;
    pub const LeftSuper: c_int = 0x20000013;
    pub const RightCtrl: c_int = 0x20000014;
    pub const RightShift: c_int = 0x20000015;
    pub const RightAlt: c_int = 0x20000016;
    pub const RightSuper: c_int = 0x20000017;
    pub const Menu: c_int = 0x20000018;
}

/// Mouse button constants
pub mod MouseButton {
    use std::os::raw::c_int;
    pub const Left: c_int = 0;
    pub const Right: c_int = 1;
    pub const Middle: c_int = 2;
}

/// Mouse cursor constants
pub mod MouseCursor {
    use std::os::raw::c_int;
    pub const None: c_int = -1;
    pub const Arrow: c_int = 0;
    pub const TextInput: c_int = 1;
    pub const ResizeAll: c_int = 2;
    pub const ResizeNS: c_int = 3;
    pub const ResizeEW: c_int = 4;
    pub const ResizeNESW: c_int = 5;
    pub const ResizeNWSE: c_int = 6;
    pub const Hand: c_int = 7;
    pub const NotAllowed: c_int = 8;
}

/// Direction constants
pub mod Dir {
    use std::os::raw::c_int;
    pub const None: c_int = -1;
    pub const Left: c_int = 0;
    pub const Right: c_int = 1;
    pub const Up: c_int = 2;
    pub const Down: c_int = 3;
}

/// Sort direction constants
pub mod SortDirection {
    use std::os::raw::c_int;
    pub const Ascending: c_int = 0;
    pub const Descending: c_int = 1;
}

/// Data type constants
pub mod DataType {
    use std::os::raw::c_int;
    pub const S8: c_int = 0;
    pub const U8: c_int = 1;
    pub const S16: c_int = 2;
    pub const U16: c_int = 3;
    pub const S32: c_int = 4;
    pub const U32: c_int = 5;
    pub const S64: c_int = 6;
    pub const U64: c_int = 7;
    pub const Float: c_int = 8;
    pub const Double: c_int = 9;
    pub const Bool: c_int = 10;
}

/// Condition constants
pub mod Cond {
    use std::os::raw::c_int;
    pub const Always: c_int = 1 << 0;
    pub const Once: c_int = 1 << 1;
    pub const FirstUseEver: c_int = 1 << 2;
    pub const Appearing: c_int = 1 << 3;
}