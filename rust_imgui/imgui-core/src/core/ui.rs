//! ImGui UI - Main user interface for building frames

use crate::math::{Vec2, Vec4, Rect};
use crate::core::config::{
    ConfigFlags, WindowFlags, ChildFlags, ItemFlags, InputTextFlags,
    TreeNodeFlags, SelectableFlags, ComboFlags,
    TabBarFlags, TabItemFlags, FocusedFlags, HoveredFlags,
    DockNodeFlags, DragDropFlags, Key, MouseButton, MouseCursor,
    Dir, SortDirection, DataType, SliderFlags, ColorEditFlags,
    PopupFlags, ViewportFlags, WindowClass, Condition,
};
use crate::core::style::{Style, StyleColor, StyleVar};
use crate::core::context::{Context, PopupData, InputTextCallbackData};
use crate::core::id_stack::Id;
use crate::core::window::Window;
use crate::io::Io;
use crate::drawing::{DrawList, DrawCmd, DrawVert, DrawIdx};
use crate::font::{Font, FontAtlas};
use crate::internal::*;

/// UI builder for frame construction
#[derive(Debug)]
pub struct Ui<'a> {
    ctx: &'a mut Context,
    current_window: Option<*mut Window>,
}

impl<'a> Ui<'a> {
    /// Create a new UI for the current frame
    pub fn new(ctx: &'a mut Context) -> Self {
        Self {
            ctx,
            current_window: ctx.current_window,
        }
    }

    /// Get the underlying context
    pub fn ctx(&self) -> &Context {
        self.ctx
    }

    /// Get mutable context
    pub fn ctx_mut(&mut self) -> &mut Context {
        self.ctx
    }

    /// Get current window
    pub fn current_window(&self) -> Option<&Window> {
        self.current_window.map(|w| unsafe { &*w })
    }

    /// Get current window mutably
    pub fn current_window_mut(&mut self) -> Option<&mut Window> {
        self.current_window.map(|w| unsafe { &mut *w })
    }

    /// Get IO
    pub fn io(&self) -> &Io {
        &self.ctx.io
    }

    /// Get IO mutably
    pub fn io_mut(&mut self) -> &mut Io {
        &mut self.ctx.io
    }

    /// Get style
    pub fn style(&self) -> &Style {
        &self.ctx.style
    }

    /// Get style mutably
    pub fn style_mut(&mut self) -> &mut Style {
        &mut self.ctx.style
    }

    /// Get font atlas
    pub fn font_atlas(&self) -> &FontAtlas {
        &self.ctx.font_atlas
    }

    /// Get font atlas mutably
    pub fn font_atlas_mut(&mut self) -> &mut FontAtlas {
        &mut self.ctx.font_atlas
    }

    /// Get current font
    pub fn font(&self) -> Option<&Font> {
        self.ctx.font.map(|f| unsafe { &*f })
    }

    /// Get current font size
    pub fn font_size(&self) -> f32 {
        self.ctx.font_size
    }

    /// Get draw list
    pub fn get_draw_list(&self) -> Option<&DrawList> {
        self.current_window.map(|w| unsafe { &(*w).draw_list_inst })
    }

    /// Get draw list mutably
    pub fn get_draw_list_mut(&mut self) -> Option<&mut DrawList> {
        self.current_window.map(|w| unsafe { &mut (*w).draw_list_inst })
    }

    /// Get background draw list
    pub fn get_background_draw_list(&mut self) -> &mut DrawList {
        if self.ctx.background_draw_list.is_none() {
            self.ctx.background_draw_list = Some(Box::leak(Box::new(DrawList::new(self.ctx.get_draw_list_shared_data()))));
        }
        unsafe { &mut *self.ctx.background_draw_list.unwrap() }
    }

    /// Get foreground draw list
    pub fn get_foreground_draw_list(&mut self) -> &mut DrawList {
        if self.ctx.foreground_draw_list.is_none() {
            self.ctx.foreground_draw_list = Some(Box::leak(Box::new(DrawList::new(self.ctx.get_draw_list_shared_data()))));
        }
        unsafe { &mut *self.ctx.foreground_draw_list.unwrap() }
    }

    // ========================================================================
    // Window API
    // ========================================================================

    /// Begin a window
    pub fn window<'b>(&'b mut self, name: impl AsRef<str>) -> WindowBuilder<'b, 'a> {
        WindowBuilder::new(self, name.as_ref().to_string())
    }

    /// Begin a child window
    pub fn child_window<'b>(&'b mut self, id: impl AsRef<str>) -> ChildWindowBuilder<'b, 'a> {
        ChildWindowBuilder::new(self, id.as_ref().to_string())
    }

    /// End current window
    pub fn end_window(&mut self) {
        // Implementation would call internal EndWindow
    }

    /// Begin a popup
    pub fn popup<'b>(&'b mut self, id: impl AsRef<str>) -> PopupBuilder<'b, 'a> {
        PopupBuilder::new(self, id.as_ref().to_string())
    }

    /// Begin a modal popup
    pub fn modal_popup<'b>(&'b mut self, id: impl AsRef<str>) -> ModalPopupBuilder<'b, 'a> {
        ModalPopupBuilder::new(self, id.as_ref().to_string())
    }

    /// Open a popup
    pub fn open_popup(&mut self, id: impl AsRef<str>) {
        let id = self.ctx.id_stack.push(id.as_ref());
        self.ctx.open_popup_stack.push(PopupData {
            id,
            window: std::ptr::null_mut(),
            parent_nav_layer: 0,
            open_frame_count: self.ctx.frame_count as i32,
            open_parent_id: 0,
            open_popup_pos: Vec2::zero(),
            open_mouse_pos: Vec2::zero(),
        });
    }

    /// Close current popup
    pub fn close_current_popup(&mut self) {
        if let Some(popup) = self.ctx.open_popup_stack.pop() {
            // Mark popup as closed
        }
    }

    /// Check if popup is open
    pub fn is_popup_open(&self, id: impl AsRef<str>) -> bool {
        let id = self.ctx.id_stack.push(id.as_ref());
        self.ctx.open_popup_stack.iter().any(|p| p.id == id)
    }

    // ========================================================================
    // Basic Widgets
    // ========================================================================

    /// Add text
    pub fn text(&mut self, text: impl AsRef<str>) {
        let text = text.as_ref();
        if let Some(dl) = self.get_draw_list_mut() {
            let pos = self.get_cursor_screen_pos();
            dl.add_text(pos, self.ctx.style.get_color(StyleColor::Text), text);
        }
        self.item_size(Vec2::new(0.0, self.get_text_line_height()));
    }

    /// Add colored text
    pub fn text_colored(&mut self, color: Vec4, text: impl AsRef<str>) {
        let text = text.as_ref();
        if let Some(dl) = self.get_draw_list_mut() {
            let pos = self.get_cursor_screen_pos();
            dl.add_text(pos, color, text);
        }
        self.item_size(Vec2::new(0.0, self.get_text_line_height()));
    }

    /// Add disabled text
    pub fn text_disabled(&mut self, text: impl AsRef<str>) {
        self.text_colored(self.ctx.style.get_color(StyleColor::TextDisabled), text);
    }

    /// Add wrapped text
    pub fn text_wrapped(&mut self, text: impl AsRef<str>) {
        let width = self.get_content_region_avail().x;
        // Would implement text wrapping
        self.text(text);
    }

    /// Add label + value
    pub fn label_text(&mut self, label: impl AsRef<str>, value: impl AsRef<str>) {
        // Would implement label+value layout
        self.text(format!("{}: {}", label.as_ref(), value.as_ref()));
    }

    /// Add bullet text
    pub fn bullet_text(&mut self, text: impl AsRef<str>) {
        self.bullet();
        self.same_line();
        self.text(text);
    }

    /// Add separator
    pub fn separator(&mut self) {
        if let Some(dl) = self.get_draw_list_mut() {
            let pos = self.get_cursor_screen_pos();
            let width = self.get_content_region_avail().x;
            dl.add_line(
                pos,
                Vec2::new(pos.x + width, pos.y),
                self.ctx.style.get_color(StyleColor::Separator),
                self.ctx.style.get_float(StyleVar::SeparatorTextBorderSize),
            );
        }
        self.item_size(Vec2::new(0.0, self.ctx.style.get_float(StyleVar::ItemSpacing).y));
    }

    /// Add horizontal separator
    pub fn separator_h(&mut self) {
        self.separator();
    }

    /// Add vertical separator
    pub fn separator_v(&mut self) {
        if let Some(dl) = self.get_draw_list_mut() {
            let pos = self.get_cursor_screen_pos();
            let height = self.get_content_region_avail().y;
            dl.add_line(
                pos,
                Vec2::new(pos.x, pos.y + height),
                self.ctx.style.get_color(StyleColor::Separator),
                self.ctx.style.get_float(StyleVar::SeparatorTextBorderSize),
            );
        }
        self.item_size(Vec2::new(self.ctx.style.get_float(StyleVar::ItemSpacing).x, 0.0));
    }

    /// Add spacing
    pub fn spacing(&mut self) {
        self.item_size(Vec2::new(0.0, self.ctx.style.get_vec2(StyleVar::ItemSpacing).y));
    }

    /// Add dummy item
    pub fn dummy(&mut self, size: Vec2) {
        self.item_size(size);
    }

    /// Add indent
    pub fn indent(&mut self, width: f32) {
        if let Some(window) = self.current_window_mut() {
            window.dc.indent += width;
        }
    }

    /// Remove indent
    pub fn unindent(&mut self, width: f32) {
        if let Some(window) = self.current_window_mut() {
            window.dc.indent -= width;
        }
    }

    /// Start a new line
    pub fn new_line(&mut self) {
        if let Some(window) = self.current_window_mut() {
            window.dc.cursor_pos.x = window.dc.cursor_start_pos.x + window.dc.indent;
            window.dc.cursor_pos.y += window.dc.current_line_height;
            window.dc.current_line_height = 0.0;
            window.dc.prev_line_height = 0.0;
        }
    }

    /// Same line
    pub fn same_line(&mut self, offset_from_start_x: f32, spacing: f32) {
        if let Some(window) = self.current_window_mut() {
            let x = if offset_from_start_x >= 0.0 {
                window.dc.cursor_start_pos.x + offset_from_start_x
            } else {
                window.dc.cursor_pos.x + spacing
            };
            window.dc.cursor_pos.x = x.max(window.dc.cursor_pos.x);
            window.dc.cursor_pos.y = window.dc.cursor_pos_prev_line.y;
        }
    }

    /// Group items
    pub fn group(&mut self) -> GroupGuard<'_, 'a> {
        GroupGuard::new(self)
    }

    // ========================================================================
    // Button Widgets
    // ========================================================================

    /// Simple button
    pub fn button(&mut self, label: impl AsRef<str>) -> bool {
        self.button_ex(label, Vec2::zero())
    }

    /// Button with size
    pub fn button_ex(&mut self, label: impl AsRef<str>, size: Vec2) -> bool {
        let label = label.as_ref();
        let id = self.get_id(label);
        let hovered = self.is_item_hovered();
        let held = self.is_item_active();
        let clicked = self.button_behavior(id, hovered, held);

        let btn_size = if size.x > 0.0 || size.y > 0.0 { size } else { self.calc_text_size(label) + self.ctx.style.get_vec2(StyleVar::FramePadding) * 2.0 };

        if let Some(dl) = self.get_draw_list_mut() {
            let pos = self.get_cursor_screen_pos();
            let color = if held { self.ctx.style.get_color(StyleColor::ButtonActive) } else if hovered { self.ctx.style.get_color(StyleColor::ButtonHovered) } else { self.ctx.style.get_color(StyleColor::Button) };
            dl.add_rect_filled(pos, pos + btn_size, color, self.ctx.style.get_float(StyleVar::FrameRounding));
            dl.add_text(pos + self.ctx.style.get_vec2(StyleVar::FramePadding), self.ctx.style.get_color(StyleColor::Button), label);
        }

        self.item_size(btn_size);
        clicked
    }

    /// Small button
    pub fn small_button(&mut self, label: impl AsRef<str>) -> bool {
        let label = label.as_ref();
        let backup_padding = self.ctx.style.get_vec2(StyleVar::FramePadding);
        self.ctx.style.set_vec2(StyleVar::FramePadding, Vec2::new(0.0, 0.0));
        let result = self.button(label);
        self.ctx.style.set_vec2(StyleVar::FramePadding, backup_padding);
        result
    }

    /// Invisible button
    pub fn invisible_button(&mut self, id: impl AsRef<str>, size: Vec2) -> bool {
        let id = self.get_id(id.as_ref());
        let hovered = self.is_item_hovered();
        let held = self.is_item_active();
        self.button_behavior(id, hovered, held);
        self.item_size(size);
        self.is_item_clicked()
    }

    /// Arrow button
    pub fn arrow_button(&mut self, id: impl AsRef<str>, dir: Dir) -> bool {
        let id = self.get_id(id.as_ref());
        let size = Vec2::splat(self.get_frame_height());
        let hovered = self.is_item_hovered();
        let held = self.is_item_active();
        let clicked = self.button_behavior(id, hovered, held);

        if let Some(dl) = self.get_draw_list_mut() {
            let pos = self.get_cursor_screen_pos();
            let center = pos + size * 0.5;
            let color = if held { self.ctx.style.get_color(StyleColor::ButtonActive) } else if hovered { self.ctx.style.get_color(StyleColor::ButtonHovered) } else { self.ctx.style.get_color(StyleColor::Button) };
            self.render_arrow(dl, center, color, dir);
        }

        self.item_size(size);
        clicked
    }

    /// Image button
    pub fn image_button(&mut self, id: impl AsRef<str>, texture_id: usize, size: Vec2, uv0: Vec2, uv1: Vec4, frame_padding: i32, bg_col: Vec4, tint_col: Vec4) -> bool {
        // Would implement image button
        false
    }

    // ========================================================================
    // Input Widgets
    // ========================================================================

    /// Text input
    pub fn input_text(&mut self, label: impl AsRef<str>, buf: &mut String) -> bool {
        self.input_text_ex(label, buf, InputTextFlags::empty(), None)
    }

    /// Text input with flags
    pub fn input_text_ex(&mut self, label: impl AsRef<str>, buf: &mut String, flags: InputTextFlags, callback: Option<fn(&mut InputTextCallbackData) -> i32>) -> bool {
        // Would implement text input
        false
    }

    /// Multi-line text input
    pub fn input_text_multiline(&mut self, label: impl AsRef<str>, buf: &mut String, size: Vec2) -> bool {
        self.input_text_multiline_ex(label, buf, size, InputTextFlags::empty(), None)
    }

    /// Multi-line text input with flags
    pub fn input_text_multiline_ex(&mut self, label: impl AsRef<str>, buf: &mut String, size: Vec2, flags: InputTextFlags, callback: Option<fn(&mut InputTextCallbackData) -> i32>) -> bool {
        // Would implement multiline text input
        false
    }

    /// Input float
    pub fn input_float(&mut self, label: impl AsRef<str>, value: &mut f32) -> bool {
        self.input_float_ex(label, value, 0.0, 0.0, "%.3f", InputTextFlags::empty())
    }

    /// Input float with step
    pub fn input_float_ex(&mut self, label: impl AsRef<str>, value: &mut f32, step: f32, step_fast: f32, format: impl AsRef<str>, flags: InputTextFlags) -> bool {
        // Would implement float input
        false
    }

    /// Input int
    pub fn input_int(&mut self, label: impl AsRef<str>, value: &mut i32) -> bool {
        self.input_int_ex(label, value, 1, 100, InputTextFlags::empty())
    }

    /// Input int with step
    pub fn input_int_ex(&mut self, label: impl AsRef<str>, value: &mut i32, step: i32, step_fast: i32, flags: InputTextFlags) -> bool {
        // Would implement int input
        false
    }

    /// Drag float
    pub fn drag_float(&mut self, label: impl AsRef<str>, value: &mut f32, speed: f32) -> bool {
        self.drag_float_ex(label, value, speed, 0.0, 0.0, "%.3f", SliderFlags::empty())
    }

    /// Drag float with range
    pub fn drag_float_ex(&mut self, label: impl AsRef<str>, value: &mut f32, speed: f32, min: f32, max: f32, format: impl AsRef<str>, flags: SliderFlags) -> bool {
        // Would implement drag float
        false
    }

    /// Drag int
    pub fn drag_int(&mut self, label: impl AsRef<str>, value: &mut i32, speed: f32) -> bool {
        self.drag_int_ex(label, value, speed, 0, 0, SliderFlags::empty())
    }

    /// Drag int with range
    pub fn drag_int_ex(&mut self, label: impl AsRef<str>, value: &mut i32, speed: f32, min: i32, max: i32, flags: SliderFlags) -> bool {
        // Would implement drag int
        false
    }

    /// Slider float
    pub fn slider_float(&mut self, label: impl AsRef<str>, value: &mut f32, min: f32, max: f32) -> bool {
        self.slider_float_ex(label, value, min, max, "%.3f", SliderFlags::empty())
    }

    /// Slider float with format
    pub fn slider_float_ex(&mut self, label: impl AsRef<str>, value: &mut f32, min: f32, max: f32, format: impl AsRef<str>, flags: SliderFlags) -> bool {
        // Would implement slider float
        false
    }

    /// Slider int
    pub fn slider_int(&mut self, label: impl AsRef<str>, value: &mut i32, min: i32, max: i32) -> bool {
        // Would implement slider int
        false
    }

    /// VSlider float
    pub fn vslider_float(&mut self, label: impl AsRef<str>, size: Vec2, value: &mut f32, min: f32, max: f32) -> bool {
        // Would implement vertical slider float
        false
    }

    /// VSlider int
    pub fn vslider_int(&mut self, label: impl AsRef<str>, size: Vec2, value: &mut i32, min: i32, max: i32) -> bool {
        // Would implement vertical slider int
        false
    }

    // ========================================================================
    // Selection Widgets
    // ========================================================================

    /// Checkbox
    pub fn checkbox(&mut self, label: impl AsRef<str>, value: &mut bool) -> bool {
        let label = label.as_ref();
        let id = self.get_id(label);
        let hovered = self.is_item_hovered();
        let held = self.is_item_active();
        let clicked = self.button_behavior(id, hovered, held);

        if clicked {
            *value = !*value;
        }

        if let Some(dl) = self.get_draw_list_mut() {
            let pos = self.get_cursor_screen_pos();
            let size = Vec2::splat(self.get_frame_height());
            let color = if *value { self.ctx.style.get_color(StyleColor::CheckMark) } else { self.ctx.style.get_color(StyleColor::FrameBg) };
            dl.add_rect_filled(pos, pos + size, color, self.ctx.style.get_float(StyleVar::FrameRounding));
            if *value {
                dl.add_rect(pos, pos + size, self.ctx.style.get_color(StyleColor::CheckMark), self.ctx.style.get_float(StyleVar::FrameRounding), 0, 2.0);
            }
        }

        self.item_size(Vec2::new(self.get_frame_height(), self.get_frame_height()));
        self.same_line(0.0, self.ctx.style.get_vec2(StyleVar::ItemInnerSpacing).x);
        self.text(label);
        clicked
    }

    /// Radio button
    pub fn radio_button(&mut self, label: impl AsRef<str>, active: bool) -> bool {
        let label = label.as_ref();
        let id = self.get_id(label);
        let hovered = self.is_item_hovered();
        let held = self.is_item_active();
        let clicked = self.button_behavior(id, hovered, held);

        if let Some(dl) = self.get_draw_list_mut() {
            let pos = self.get_cursor_screen_pos();
            let radius = self.get_frame_height() * 0.5;
            let center = pos + Vec2::splat(radius);
            let color = if active { self.ctx.style.get_color(StyleColor::CheckMark) } else { self.ctx.style.get_color(StyleColor::FrameBg) };
            dl.add_circle_filled(center, radius - 1.0, color, 16);
            dl.add_circle(center, radius, self.ctx.style.get_color(StyleColor::Border), 16, 1.0);
        }

        self.item_size(Vec2::new(self.get_frame_height(), self.get_frame_height()));
        self.same_line(0.0, self.ctx.style.get_vec2(StyleVar::ItemInnerSpacing).x);
        self.text(label);
        clicked
    }

    /// Radio button with value
    pub fn radio_button_value<T: PartialEq>(&mut self, label: impl AsRef<str>, value: &mut T, button_value: T) -> bool {
        let active = *value == button_value;
        if self.radio_button(label, active) {
            *value = button_value;
            true
        } else {
            false
        }
    }

    /// Combo box
    pub fn combo(&mut self, label: impl AsRef<str>, current: &mut i32, items: &[&str]) -> bool {
        self.combo_ex(label, current, items, ComboFlags::empty())
    }

    /// Combo box with flags
    pub fn combo_ex(&mut self, label: impl AsRef<str>, current: &mut i32, items: &[&str], flags: ComboFlags) -> bool {
        // Would implement combo
        false
    }

    /// List box
    pub fn list_box(&mut self, label: impl AsRef<str>, current: &mut i32, items: &[&str]) -> bool {
        self.list_box_ex(label, current, items, Vec2::zero())
    }

    /// List box with size
    pub fn list_box_ex(&mut self, label: impl AsRef<str>, current: &mut i32, items: &[&str], size: Vec2) -> bool {
        // Would implement list box
        false
    }

    /// Selectable
    pub fn selectable(&mut self, label: impl AsRef<str>, selected: bool) -> bool {
        self.selectable_ex(label, selected, SelectableFlags::empty(), Vec2::zero())
    }

    /// Selectable with flags
    pub fn selectable_ex(&mut self, label: impl AsRef<str>, selected: bool, flags: SelectableFlags, size: Vec2) -> bool {
        // Would implement selectable
        false
    }

    // ========================================================================
    // Tree Widgets
    // ========================================================================

    /// Tree node
    pub fn tree_node(&mut self, label: impl AsRef<str>) -> bool {
        self.tree_node_ex(label, TreeNodeFlags::empty())
    }

    /// Tree node with flags
    pub fn tree_node_ex(&mut self, label: impl AsRef<str>, flags: TreeNodeFlags) -> bool {
        // Would implement tree node
        false
    }

    /// Tree push
    pub fn tree_push(&mut self, id: impl AsRef<str>) {
        // Would implement tree push
    }

    /// Tree pop
    pub fn tree_pop(&mut self) {
        // Would implement tree pop
    }

    /// Collapsing header
    pub fn collapsing_header(&mut self, label: impl AsRef<str>) -> bool {
        self.collapsing_header_ex(label, TreeNodeFlags::empty())
    }

    /// Collapsing header with flags
    pub fn collapsing_header_ex(&mut self, label: impl AsRef<str>, flags: TreeNodeFlags) -> bool {
        // Would implement collapsing header
        false
    }

    /// Set next item open
    pub fn set_next_item_open(&mut self, open: bool, cond: Condition) {
        self.ctx.next_item_data.has_open = true;
        self.ctx.next_item_data.open_cond = cond;
        self.ctx.next_item_data.open_val = open;
    }

    // ========================================================================
    // Tab Widgets
    // ========================================================================

    /// Begin tab bar
    pub fn tab_bar(&mut self, id: impl AsRef<str>) -> TabBarBuilder<'_, 'a> {
        TabBarBuilder::new(self, id.as_ref().to_string())
    }

    /// Begin tab item
    pub fn tab_item(&mut self, label: impl AsRef<str>) -> TabItemBuilder<'_, 'a> {
        TabItemBuilder::new(self, label.as_ref().to_string())
    }

    // ========================================================================
    // Menu Widgets
    // ========================================================================

    /// Begin main menu bar
    pub fn main_menu_bar(&mut self) -> bool {
        // Would implement main menu bar
        false
    }

    /// End main menu bar
    pub fn end_main_menu_bar(&mut self) {
        // Would implement end main menu bar
    }

    /// Begin menu bar
    pub fn menu_bar(&mut self) -> bool {
        // Would implement menu bar
        false
    }

    /// End menu bar
    pub fn end_menu_bar(&mut self) {
        // Would implement end menu bar
    }

    /// Begin menu
    pub fn menu(&mut self, label: impl AsRef<str>) -> bool {
        // Would implement menu
        false
    }

    /// End menu
    pub fn end_menu(&mut self) {
        // Would implement end menu
    }

    /// Menu item
    pub fn menu_item(&mut self, label: impl AsRef<str>) -> bool {
        // Would implement menu item
        false
    }

    /// Menu item with shortcut
    pub fn menu_item_ex(&mut self, label: impl AsRef<str>, shortcut: impl AsRef<str>, selected: bool, enabled: bool) -> bool {
        // Would implement menu item with shortcut
        false
    }

    // ========================================================================
    // Tooltip & Popup
    // ========================================================================

    /// Begin tooltip
    pub fn begin_tooltip(&mut self) {
        // Would implement tooltip
    }

    /// End tooltip
    pub fn end_tooltip(&mut self) {
        // Would implement end tooltip
    }

    /// Set tooltip
    pub fn set_tooltip(&mut self, text: impl AsRef<str>) {
        self.begin_tooltip();
        self.text(text);
        self.end_tooltip();
    }

    // ========================================================================
    // Drag and Drop
    // ========================================================================

    /// Begin drag drop source
    pub fn begin_drag_drop_source(&mut self, flags: DragDropFlags) -> bool {
        // Would implement drag drop source
        false
    }

    /// End drag drop source
    pub fn end_drag_drop_source(&mut self) {
        // Would implement end drag drop source
    }

    /// Set drag drop payload
    pub fn set_drag_drop_payload(&mut self, type_name: impl AsRef<str>, data: &[u8], cond: Condition) -> bool {
        // Would implement set drag drop payload
        false
    }

    /// Begin drag drop target
    pub fn begin_drag_drop_target(&mut self) -> bool {
        // Would implement drag drop target
        false
    }

    /// End drag drop target
    pub fn end_drag_drop_target(&mut self) {
        // Would implement end drag drop target
    }

    /// Accept drag drop payload
    pub fn accept_drag_drop_payload(&mut self, type_name: impl AsRef<str>, flags: DragDropFlags) -> Option<&[u8]> {
        // Would implement accept drag drop payload
        None
    }

    // ========================================================================
    // Color Widgets
    // ========================================================================

    /// Color edit 3
    pub fn color_edit3(&mut self, label: impl AsRef<str>, color: &mut [f32; 3]) -> bool {
        // Would implement color edit 3
        false
    }

    /// Color edit 4
    pub fn color_edit4(&mut self, label: impl AsRef<str>, color: &mut [f32; 4]) -> bool {
        // Would implement color edit 4
        false
    }

    /// Color picker 3
    pub fn color_picker3(&mut self, label: impl AsRef<str>, color: &mut [f32; 3]) -> bool {
        // Would implement color picker 3
        false
    }

    /// Color picker 4
    pub fn color_picker4(&mut self, label: impl AsRef<str>, color: &mut [f32; 4]) -> bool {
        // Would implement color picker 4
        false
    }

    /// Color button
    pub fn color_button(&mut self, id: impl AsRef<str>, color: Vec4, flags: ColorEditFlags, size: Vec2) -> bool {
        // Would implement color button
        false
    }

    // ========================================================================
    // Progress & Plot Widgets
    // ========================================================================

    /// Progress bar
    pub fn progress_bar(&mut self, fraction: f32, size: Vec2, overlay: impl AsRef<str>) {
        // Would implement progress bar
    }

    /// Plot lines
    pub fn plot_lines(&mut self, label: impl AsRef<str>, values: &[f32], scale_min: f32, scale_max: f32, size: Vec2) {
        // Would implement plot lines
    }

    /// Plot histogram
    pub fn plot_histogram(&mut self, label: impl AsRef<str>, values: &[f32], scale_min: f32, scale_max: f32, size: Vec2) {
        // Would implement plot histogram
    }

    // ========================================================================
    // Utility Functions
    // ========================================================================

    /// Get cursor screen position
    pub fn get_cursor_screen_pos(&self) -> Vec2 {
        if let Some(window) = self.current_window() {
            window.dc.cursor_pos
        } else {
            Vec2::zero()
        }
    }

    /// Get cursor position
    pub fn get_cursor_pos(&self) -> Vec2 {
        if let Some(window) = self.current_window() {
            window.dc.cursor_pos - window.pos
        } else {
            Vec2::zero()
        }
    }

    /// Set cursor position
    pub fn set_cursor_pos(&mut self, pos: Vec2) {
        if let Some(window) = self.current_window_mut() {
            window.dc.cursor_pos = window.pos + pos;
        }
    }

    /// Get content region available
    pub fn get_content_region_avail(&self) -> Vec2 {
        if let Some(window) = self.current_window() {
            window.content_region_rect.max - window.dc.cursor_pos
        } else {
            Vec2::zero()
        }
    }

    /// Get content region max
    pub fn get_content_region_max(&self) -> Vec2 {
        if let Some(window) = self.current_window() {
            window.content_region_rect.max
        } else {
            Vec2::zero()
        }
    }

    /// Get window position
    pub fn get_window_pos(&self) -> Vec2 {
        if let Some(window) = self.current_window() {
            window.pos
        } else {
            Vec2::zero()
        }
    }

    /// Get window size
    pub fn get_window_size(&self) -> Vec2 {
        if let Some(window) = self.current_window() {
            window.size
        } else {
            Vec2::zero()
        }
    }

    /// Get window width
    pub fn get_window_width(&self) -> f32 {
        self.get_window_size().x
    }

    /// Get window height
    pub fn get_window_height(&self) -> f32 {
        self.get_window_size().y
    }

    /// Get text line height
    pub fn get_text_line_height(&self) -> f32 {
        self.ctx.font_size
    }

    /// Get text line height with spacing
    pub fn get_text_line_height_with_spacing(&self) -> f32 {
        self.ctx.font_size + self.ctx.style.get_vec2(StyleVar::ItemSpacing).y
    }

    /// Get frame height
    pub fn get_frame_height(&self) -> f32 {
        self.ctx.font_size + self.ctx.style.get_vec2(StyleVar::FramePadding).y * 2.0
    }

    /// Get frame height with spacing
    pub fn get_frame_height_with_spacing(&self) -> f32 {
        self.get_frame_height() + self.ctx.style.get_vec2(StyleVar::ItemSpacing).y
    }

    /// Calculate text size
    pub fn calc_text_size(&self, text: impl AsRef<str>) -> Vec2 {
        // Would use font to calculate
        Vec2::new(text.as_ref().len() as f32 * self.ctx.font_size * 0.5, self.ctx.font_size)
    }

    /// Get ID from string
    pub fn get_id(&self, str_id: impl AsRef<str>) -> Id {
        // Would hash string with current ID stack
        str_id.as_ref().len() as Id
    }

    /// Get ID from pointer
    pub fn get_id_ptr(&self, ptr: *const std::ffi::c_void) -> Id {
        ptr as Id
    }

    /// Push ID
    pub fn push_id(&mut self, id: impl AsRef<str>) {
        self.ctx.id_stack.push(id.as_ref());
    }

    /// Pop ID
    pub fn pop_id(&mut self) {
        self.ctx.id_stack.pop();
    }

    /// Push item flag
    pub fn push_item_flag(&mut self, flag: ItemFlags, enabled: bool) {
        if let Some(window) = self.current_window_mut() {
            if enabled {
                window.dc.item_flags |= flag;
            } else {
                window.dc.item_flags &= !flag;
            }
        }
    }

    /// Pop item flag
    pub fn pop_item_flag(&mut self) {
        // Would restore previous item flags
    }

    /// Item size
    pub fn item_size(&mut self, size: Vec2) {
        if let Some(window) = self.current_window_mut() {
            window.dc.current_line_height = window.dc.current_line_height.max(size.y);
            window.dc.cursor_pos.y += size.y;
            window.dc.cursor_pos_prev_line = window.dc.cursor_pos;
            window.dc.prev_line_height = size.y;
        }
    }

    /// Item add
    pub fn item_add(&mut self, bb: Rect, id: Id) -> bool {
        // Would implement item add logic
        true
    }

    /// Button behavior
    pub fn button_behavior(&mut self, id: Id, hovered: bool, held: bool) -> bool {
        // Would implement button behavior
        false
    }

    /// Is item hovered
    pub fn is_item_hovered(&self) -> bool {
        // Would check hovered state
        false
    }

    /// Is item active
    pub fn is_item_active(&self) -> bool {
        // Would check active state
        false
    }

    /// Is item clicked
    pub fn is_item_clicked(&self) -> bool {
        // Would check clicked state
        false
    }

    /// Is item visible
    pub fn is_item_visible(&self) -> bool {
        // Would check visible state
        true
    }

    /// Is item edited
    pub fn is_item_edited(&self) -> bool {
        // Would check edited state
        false
    }

    /// Is item activated
    pub fn is_item_activated(&self) -> bool {
        // Would check activated state
        false
    }

    /// Is item deactivated
    pub fn is_item_deactivated(&self) -> bool {
        // Would check deactivated state
        false
    }

    /// Is item toggled open
    pub fn is_item_toggled_open(&self) -> bool {
        // Would check toggled open state
        false
    }

    /// Is any item hovered
    pub fn is_any_item_hovered(&self) -> bool {
        // Would check any item hovered
        false
    }

    /// Is any item active
    pub fn is_any_item_active(&self) -> bool {
        // Would check any item active
        false
    }

    /// Is any item focused
    pub fn is_any_item_focused(&self) -> bool {
        // Would check any item focused
        false
    }

    /// Get item rect min
    pub fn get_item_rect_min(&self) -> Vec2 {
        if let Some(window) = self.current_window() {
            window.dc.cursor_pos
        } else {
            Vec2::zero()
        }
    }

    /// Get item rect max
    pub fn get_item_rect_max(&self) -> Vec2 {
        if let Some(window) = self.current_window() {
            window.dc.cursor_pos + window.dc.cursor_max_pos
        } else {
            Vec2::zero()
        }
    }

    /// Get item rect size
    pub fn get_item_rect_size(&self) -> Vec2 {
        self.get_item_rect_max() - self.get_item_rect_min()
    }

    /// Render arrow
    fn render_arrow(&self, dl: &mut DrawList, pos: Vec2, color: Vec4, dir: Dir) {
        let size = self.get_frame_height() * 0.4;
        let half_size = size * 0.5;
        match dir {
            Dir::Left => {
                dl.add_triangle_filled(
                    Vec2::new(pos.x + half_size, pos.y - half_size),
                    Vec2::new(pos.x - half_size, pos.y),
                    Vec2::new(pos.x + half_size, pos.y + half_size),
                    color,
                );
            }
            Dir::Right => {
                dl.add_triangle_filled(
                    Vec2::new(pos.x - half_size, pos.y - half_size),
                    Vec2::new(pos.x + half_size, pos.y),
                    Vec2::new(pos.x - half_size, pos.y + half_size),
                    color,
                );
            }
            Dir::Up => {
                dl.add_triangle_filled(
                    Vec2::new(pos.x - half_size, pos.y + half_size),
                    Vec2::new(pos.x, pos.y - half_size),
                    Vec2::new(pos.x + half_size, pos.y + half_size),
                    color,
                );
            }
            Dir::Down => {
                dl.add_triangle_filled(
                    Vec2::new(pos.x - half_size, pos.y - half_size),
                    Vec2::new(pos.x, pos.y + half_size),
                    Vec2::new(pos.x + half_size, pos.y - half_size),
                    color,
                );
            }
            _ => {}
        }
    }
}

/// Window builder
pub struct WindowBuilder<'ui, 'ctx> {
    ui: &'ui mut Ui<'ctx>,
    name: String,
    flags: WindowFlags,
    size: Option<Vec2>,
    pos: Option<Vec2>,
    collapsed: Option<bool>,
    bg_alpha: Option<f32>,
}

impl<'ui, 'ctx> WindowBuilder<'ui, 'ctx> {
    fn new(ui: &'ui mut Ui<'ctx>, name: String) -> Self {
        Self {
            ui,
            name,
            flags: WindowFlags::NONE,
            size: None,
            pos: None,
            collapsed: None,
            bg_alpha: None,
        }
    }

    pub fn flags(mut self, flags: WindowFlags) -> Self {
        self.flags = flags;
        self
    }

    pub fn size(mut self, size: Vec2, cond: Condition) -> Self {
        self.size = Some(size);
        self.ui.ctx.next_window_data.has_size = true;
        self.ui.ctx.next_window_data.size_val = size;
        self.ui.ctx.next_window_data.size_cond = cond;
        self
    }

    pub fn pos(mut self, pos: Vec2, cond: Condition) -> Self {
        self.pos = Some(pos);
        self.ui.ctx.next_window_data.has_pos = true;
        self.ui.ctx.next_window_data.pos_val = pos;
        self.ui.ctx.next_window_data.pos_cond = cond;
        self
    }

    pub fn collapsed(mut self, collapsed: bool, cond: Condition) -> Self {
        self.collapsed = Some(collapsed);
        self.ui.ctx.next_window_data.has_collapsed = true;
        self.ui.ctx.next_window_data.collapsed_val = collapsed;
        self.ui.ctx.next_window_data.collapsed_cond = cond;
        self
    }

    pub fn bg_alpha(mut self, alpha: f32, cond: Condition) -> Self {
        self.bg_alpha = Some(alpha);
        self.ui.ctx.next_window_data.has_bg_alpha = true;
        self.ui.ctx.next_window_data.bg_alpha_val = alpha;
        self.ui.ctx.next_window_data.bg_alpha_cond = cond;
        self
    }

    pub fn build<F: FnOnce(&mut Ui)>(self, f: F) {
        // Would call BeginWindow and then f, then EndWindow
        f(self.ui);
    }
}

/// Child window builder
pub struct ChildWindowBuilder<'ui, 'ctx> {
    ui: &'ui mut Ui<'ctx>,
    id: String,
    flags: ChildFlags,
    size: Vec2,
}

impl<'ui, 'ctx> ChildWindowBuilder<'ui, 'ctx> {
    fn new(ui: &'ui mut Ui<'ctx>, id: String) -> Self {
        Self {
            ui,
            id,
            flags: ChildFlags::NONE,
            size: Vec2::zero(),
        }
    }

    pub fn flags(mut self, flags: ChildFlags) -> Self {
        self.flags = flags;
        self
    }

    pub fn size(mut self, size: Vec2) -> Self {
        self.size = size;
        self
    }

    pub fn build<F: FnOnce(&mut Ui)>(self, f: F) {
        // Would call BeginChild and then f, then EndChild
        f(self.ui);
    }
}

/// Popup builder
pub struct PopupBuilder<'ui, 'ctx> {
    ui: &'ui mut Ui<'ctx>,
    id: String,
    flags: WindowFlags,
}

impl<'ui, 'ctx> PopupBuilder<'ui, 'ctx> {
    fn new(ui: &'ui mut Ui<'ctx>, id: String) -> Self {
        Self {
            ui,
            id,
            flags: WindowFlags::POPUP,
        }
    }

    pub fn build<F: FnOnce(&mut Ui)>(self, f: F) {
        // Would call BeginPopup and then f, then EndPopup
        f(self.ui);
    }
}

/// Modal popup builder
pub struct ModalPopupBuilder<'ui, 'ctx> {
    ui: &'ui mut Ui<'ctx>,
    id: String,
    flags: WindowFlags,
}

impl<'ui, 'ctx> ModalPopupBuilder<'ui, 'ctx> {
    fn new(ui: &'ui mut Ui<'ctx>, id: String) -> Self {
        Self {
            ui,
            id,
            flags: WindowFlags::MODAL | WindowFlags::POPUP,
        }
    }

    pub fn build<F: FnOnce(&mut Ui)>(self, f: F) {
        // Would call BeginPopupModal and then f, then EndPopup
        f(self.ui);
    }
}

/// Group guard for RAII
pub struct GroupGuard<'ui, 'ctx> {
    ui: &'ui mut Ui<'ctx>,
}

impl<'ui, 'ctx> GroupGuard<'ui, 'ctx> {
    fn new(ui: &'ui mut Ui<'ctx>) -> Self {
        // Would call BeginGroup
        Self { ui }
    }
}

impl<'ui, 'ctx> Drop for GroupGuard<'ui, 'ctx> {
    fn drop(&mut self) {
        // Would call EndGroup
    }
}

/// Tab bar builder
pub struct TabBarBuilder<'ui, 'ctx> {
    ui: &'ui mut Ui<'ctx>,
    id: String,
    flags: TabBarFlags,
}

impl<'ui, 'ctx> TabBarBuilder<'ui, 'ctx> {
    fn new(ui: &'ui mut Ui<'ctx>, id: String) -> Self {
        Self {
            ui,
            id,
            flags: TabBarFlags::DEFAULT,
        }
    }

    pub fn flags(mut self, flags: TabBarFlags) -> Self {
        self.flags = flags;
        self
    }

    pub fn build<F: FnOnce(&mut Ui)>(self, f: F) {
        // Would call BeginTabBar and then f, then EndTabBar
        f(self.ui);
    }
}

/// Tab item builder
pub struct TabItemBuilder<'ui, 'ctx> {
    ui: &'ui mut Ui<'ctx>,
    label: String,
    flags: TabItemFlags,
}

impl<'ui, 'ctx> TabItemBuilder<'ui, 'ctx> {
    fn new(ui: &'ui mut Ui<'ctx>, label: String) -> Self {
        Self {
            ui,
            label,
            flags: TabItemFlags::NONE,
        }
    }

    pub fn flags(mut self, flags: TabItemFlags) -> Self {
        self.flags = flags;
        self
    }

    pub fn build<F: FnOnce(&mut Ui)>(self, f: F) -> bool {
        // Would call BeginTabItem and then f, then EndTabItem
        f(self.ui);
        true
    }
}

/// UI builder for frame construction
#[derive(Debug)]
pub struct UiBuilder<'a> {
    pub ui: &'a mut Ui<'a>,
}

impl<'a> UiBuilder<'a> {
    pub fn new(ui: &'a mut Ui<'a>) -> Self {
        Self { ui }
    }
}