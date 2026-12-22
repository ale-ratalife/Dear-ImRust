//! Style system for ImGui

use crate::math::{Vec2, Vec4, Rect};
use bitflags::bitflags;

/// Style variable indices
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(u32)]
pub enum StyleVar {
    #[default]
    Alpha = 0,
    DisabledAlpha = 1,
    WindowPadding = 2,
    WindowRounding = 3,
    WindowBorderSize = 4,
    WindowMinSize = 5,
    WindowTitleAlign = 6,
    ChildRounding = 7,
    ChildBorderSize = 8,
    PopupRounding = 9,
    PopupBorderSize = 10,
    FramePadding = 11,
    FrameRounding = 12,
    FrameBorderSize = 13,
    ItemSpacing = 14,
    ItemInnerSpacing = 15,
    IndentSpacing = 16,
    CellPadding = 17,
    ScrollbarSize = 18,
    ScrollbarRounding = 19,
    GrabMinSize = 20,
    GrabRounding = 21,
    TabRounding = 22,
    TabBorderSize = 23,
    TabBarBorderSize = 24,
    TabBarOverlineSize = 25,
    TableAngledHeadersAngle = 26,
    TableAngledHeadersTextAlign = 27,
    ButtonTextAlign = 28,
    SelectableTextAlign = 29,
    SeparatorTextBorderSize = 30,
    SeparatorTextAlign = 31,
    SeparatorTextPadding = 32,
    DockingSeparatorSize = 33,
    Count = 34,
}

impl StyleVar {
    /// Check if this style var is a Vec2
    pub fn is_vec2(self) -> bool {
        matches!(self,
            StyleVar::WindowPadding |
            StyleVar::WindowMinSize |
            StyleVar::WindowTitleAlign |
            StyleVar::FramePadding |
            StyleVar::ItemSpacing |
            StyleVar::ItemInnerSpacing |
            StyleVar::CellPadding |
            StyleVar::TabBarOverlineSize |
            StyleVar::TableAngledHeadersTextAlign |
            StyleVar::ButtonTextAlign |
            StyleVar::SelectableTextAlign |
            StyleVar::SeparatorTextAlign |
            StyleVar::SeparatorTextPadding
        )
    }

    /// Check if this style var is a float
    pub fn is_float(self) -> bool {
        !self.is_vec2() && self != StyleVar::Count
    }
}

/// Style color indices
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(u32)]
pub enum StyleColor {
    #[default]
    Text = 0,
    TextDisabled = 1,
    WindowBg = 2,
    ChildBg = 3,
    PopupBg = 4,
    Border = 5,
    BorderShadow = 6,
    FrameBg = 7,
    FrameBgHovered = 8,
    FrameBgActive = 9,
    TitleBg = 10,
    TitleBgActive = 11,
    TitleBgCollapsed = 12,
    MenuBarBg = 13,
    ScrollbarBg = 14,
    ScrollbarGrab = 15,
    ScrollbarGrabHovered = 16,
    ScrollbarGrabActive = 17,
    CheckMark = 18,
    SliderGrab = 19,
    SliderGrabActive = 20,
    Button = 21,
    ButtonHovered = 22,
    ButtonActive = 23,
    Header = 24,
    HeaderHovered = 25,
    HeaderActive = 26,
    Separator = 27,
    SeparatorHovered = 28,
    SeparatorActive = 29,
    ResizeGrip = 30,
    ResizeGripHovered = 31,
    ResizeGripActive = 32,
    Tab = 33,
    TabHovered = 34,
    TabActive = 35,
    TabUnfocused = 36,
    TabUnfocusedActive = 37,
    PlotLines = 38,
    PlotLinesHovered = 39,
    PlotHistogram = 40,
    PlotHistogramHovered = 41,
    TableHeaderBg = 42,
    TableBorderStrong = 43,
    TableBorderLight = 44,
    TableRowBg = 45,
    TableRowBgAlt = 46,
    TextSelectedBg = 47,
    DragDropTarget = 48,
    NavHighlight = 49,
    NavWindowingHighlight = 50,
    NavWindowingDimBg = 51,
    ModalWindowDimBg = 52,
    Count = 53,
}

impl StyleColor {
    /// Get default color for this style color
    pub fn default_color(self) -> Vec4 {
        // Classic ImGui dark theme colors
        match self {
            StyleColor::Text => Vec4::new(1.00, 1.00, 1.00, 1.00),
            StyleColor::TextDisabled => Vec4::new(0.50, 0.50, 0.50, 1.00),
            StyleColor::WindowBg => Vec4::new(0.06, 0.06, 0.06, 0.94),
            StyleColor::ChildBg => Vec4::new(0.00, 0.00, 0.00, 0.00),
            StyleColor::PopupBg => Vec4::new(0.08, 0.08, 0.08, 0.94),
            StyleColor::Border => Vec4::new(0.43, 0.43, 0.50, 0.50),
            StyleColor::BorderShadow => Vec4::new(0.00, 0.00, 0.00, 0.00),
            StyleColor::FrameBg => Vec4::new(0.16, 0.29, 0.48, 0.54),
            StyleColor::FrameBgHovered => Vec4::new(0.26, 0.59, 0.98, 0.40),
            StyleColor::FrameBgActive => Vec4::new(0.26, 0.59, 0.98, 0.67),
            StyleColor::TitleBg => Vec4::new(0.04, 0.04, 0.04, 1.00),
            StyleColor::TitleBgActive => Vec4::new(0.16, 0.29, 0.48, 1.00),
            StyleColor::TitleBgCollapsed => Vec4::new(0.00, 0.00, 0.00, 0.51),
            StyleColor::MenuBarBg => Vec4::new(0.14, 0.14, 0.14, 1.00),
            StyleColor::ScrollbarBg => Vec4::new(0.02, 0.02, 0.02, 0.53),
            StyleColor::ScrollbarGrab => Vec4::new(0.31, 0.31, 0.31, 1.00),
            StyleColor::ScrollbarGrabHovered => Vec4::new(0.41, 0.41, 0.41, 1.00),
            StyleColor::ScrollbarGrabActive => Vec4::new(0.51, 0.51, 0.51, 1.00),
            StyleColor::CheckMark => Vec4::new(0.26, 0.59, 0.98, 1.00),
            StyleColor::SliderGrab => Vec4::new(0.24, 0.52, 0.88, 1.00),
            StyleColor::SliderGrabActive => Vec4::new(0.26, 0.59, 0.98, 1.00),
            StyleColor::Button => Vec4::new(0.26, 0.59, 0.98, 0.40),
            StyleColor::ButtonHovered => Vec4::new(0.26, 0.59, 0.98, 1.00),
            StyleColor::ButtonActive => Vec4::new(0.06, 0.53, 0.98, 1.00),
            StyleColor::Header => Vec4::new(0.26, 0.59, 0.98, 0.31),
            StyleColor::HeaderHovered => Vec4::new(0.26, 0.59, 0.98, 0.80),
            StyleColor::HeaderActive => Vec4::new(0.26, 0.59, 0.98, 1.00),
            StyleColor::Separator => Vec4::new(0.43, 0.43, 0.50, 0.50),
            StyleColor::SeparatorHovered => Vec4::new(0.10, 0.40, 0.75, 0.78),
            StyleColor::SeparatorActive => Vec4::new(0.10, 0.40, 0.75, 1.00),
            StyleColor::ResizeGrip => Vec4::new(0.26, 0.59, 0.98, 0.25),
            StyleColor::ResizeGripHovered => Vec4::new(0.26, 0.59, 0.98, 0.67),
            StyleColor::ResizeGripActive => Vec4::new(0.26, 0.59, 0.98, 0.95),
            StyleColor::Tab => Vec4::new(0.18, 0.35, 0.58, 0.86),
            StyleColor::TabHovered => Vec4::new(0.26, 0.59, 0.98, 0.80),
            StyleColor::TabActive => Vec4::new(0.20, 0.41, 0.68, 1.00),
            StyleColor::TabUnfocused => Vec4::new(0.07, 0.10, 0.15, 0.97),
            StyleColor::TabUnfocusedActive => Vec4::new(0.14, 0.26, 0.42, 1.00),
            StyleColor::PlotLines => Vec4::new(0.61, 0.61, 0.61, 1.00),
            StyleColor::PlotLinesHovered => Vec4::new(1.00, 0.43, 0.35, 1.00),
            StyleColor::PlotHistogram => Vec4::new(0.90, 0.70, 0.00, 1.00),
            StyleColor::PlotHistogramHovered => Vec4::new(1.00, 0.60, 0.00, 1.00),
            StyleColor::TableHeaderBg => Vec4::new(0.19, 0.19, 0.20, 1.00),
            StyleColor::TableBorderStrong => Vec4::new(0.31, 0.31, 0.35, 1.00),
            StyleColor::TableBorderLight => Vec4::new(0.23, 0.23, 0.25, 1.00),
            StyleColor::TableRowBg => Vec4::new(0.00, 0.00, 0.00, 0.00),
            StyleColor::TableRowBgAlt => Vec4::new(1.00, 1.00, 1.00, 0.06),
            StyleColor::TextSelectedBg => Vec4::new(0.26, 0.59, 0.98, 0.35),
            StyleColor::DragDropTarget => Vec4::new(1.00, 1.00, 0.00, 0.90),
            StyleColor::NavHighlight => Vec4::new(0.26, 0.59, 0.98, 1.00),
            StyleColor::NavWindowingHighlight => Vec4::new(1.00, 1.00, 1.00, 0.70),
            StyleColor::NavWindowingDimBg => Vec4::new(0.80, 0.80, 0.80, 0.20),
            StyleColor::ModalWindowDimBg => Vec4::new(0.80, 0.80, 0.80, 0.35),
            StyleColor::Count => Vec4::zero(),
        }
    }

    /// Get light theme color
    pub fn light_color(self) -> Vec4 {
        match self {
            StyleColor::Text => Vec4::new(0.00, 0.00, 0.00, 1.00),
            StyleColor::TextDisabled => Vec4::new(0.60, 0.60, 0.60, 1.00),
            StyleColor::WindowBg => Vec4::new(1.00, 1.00, 1.00, 1.00),
            StyleColor::ChildBg => Vec4::new(1.00, 1.00, 1.00, 0.00),
            StyleColor::PopupBg => Vec4::new(1.00, 1.00, 1.00, 0.94),
            StyleColor::Border => Vec4::new(0.00, 0.00, 0.00, 0.30),
            StyleColor::BorderShadow => Vec4::new(0.00, 0.00, 0.00, 0.00),
            StyleColor::FrameBg => Vec4::new(0.94, 0.94, 0.94, 0.54),
            StyleColor::FrameBgHovered => Vec4::new(0.26, 0.59, 0.98, 0.40),
            StyleColor::FrameBgActive => Vec4::new(0.26, 0.59, 0.98, 0.67),
            StyleColor::TitleBg => Vec4::new(0.96, 0.96, 0.96, 1.00),
            StyleColor::TitleBgActive => Vec4::new(0.82, 0.82, 0.82, 1.00),
            StyleColor::TitleBgCollapsed => Vec4::new(1.00, 1.00, 1.00, 0.51),
            StyleColor::MenuBarBg => Vec4::new(0.86, 0.86, 0.86, 1.00),
            StyleColor::ScrollbarBg => Vec4::new(0.98, 0.98, 0.98, 0.53),
            StyleColor::ScrollbarGrab => Vec4::new(0.69, 0.69, 0.69, 1.00),
            StyleColor::ScrollbarGrabHovered => Vec4::new(0.59, 0.59, 0.59, 1.00),
            StyleColor::ScrollbarGrabActive => Vec4::new(0.49, 0.49, 0.49, 1.00),
            StyleColor::CheckMark => Vec4::new(0.26, 0.59, 0.98, 1.00),
            StyleColor::SliderGrab => Vec4::new(0.24, 0.52, 0.88, 1.00),
            StyleColor::SliderGrabActive => Vec4::new(0.26, 0.59, 0.98, 1.00),
            StyleColor::Button => Vec4::new(0.26, 0.59, 0.98, 0.40),
            StyleColor::ButtonHovered => Vec4::new(0.26, 0.59, 0.98, 1.00),
            StyleColor::ButtonActive => Vec4::new(0.06, 0.53, 0.98, 1.00),
            StyleColor::Header => Vec4::new(0.26, 0.59, 0.98, 0.31),
            StyleColor::HeaderHovered => Vec4::new(0.26, 0.59, 0.98, 0.80),
            StyleColor::HeaderActive => Vec4::new(0.26, 0.59, 0.98, 1.00),
            StyleColor::Separator => Vec4::new(0.00, 0.00, 0.00, 0.30),
            StyleColor::SeparatorHovered => Vec4::new(0.10, 0.40, 0.75, 0.78),
            StyleColor::SeparatorActive => Vec4::new(0.10, 0.40, 0.75, 1.00),
            StyleColor::ResizeGrip => Vec4::new(0.26, 0.59, 0.98, 0.25),
            StyleColor::ResizeGripHovered => Vec4::new(0.26, 0.59, 0.98, 0.67),
            StyleColor::ResizeGripActive => Vec4::new(0.26, 0.59, 0.98, 0.95),
            StyleColor::Tab => Vec4::new(0.86, 0.86, 0.86, 0.86),
            StyleColor::TabHovered => Vec4::new(0.26, 0.59, 0.98, 0.80),
            StyleColor::TabActive => Vec4::new(0.72, 0.72, 0.72, 1.00),
            StyleColor::TabUnfocused => Vec4::new(0.97, 0.97, 0.97, 0.97),
            StyleColor::TabUnfocusedActive => Vec4::new(0.86, 0.86, 0.86, 1.00),
            StyleColor::PlotLines => Vec4::new(0.39, 0.39, 0.39, 1.00),
            StyleColor::PlotLinesHovered => Vec4::new(1.00, 0.43, 0.35, 1.00),
            StyleColor::PlotHistogram => Vec4::new(0.90, 0.70, 0.00, 1.00),
            StyleColor::PlotHistogramHovered => Vec4::new(1.00, 0.60, 0.00, 1.00),
            StyleColor::TableHeaderBg => Vec4::new(0.78, 0.78, 0.78, 1.00),
            StyleColor::TableBorderStrong => Vec4::new(0.57, 0.57, 0.57, 1.00),
            StyleColor::TableBorderLight => Vec4::new(0.68, 0.68, 0.68, 1.00),
            StyleColor::TableRowBg => Vec4::new(0.00, 0.00, 0.00, 0.00),
            StyleColor::TableRowBgAlt => Vec4::new(0.00, 0.00, 0.00, 0.06),
            StyleColor::TextSelectedBg => Vec4::new(0.26, 0.59, 0.98, 0.35),
            StyleColor::DragDropTarget => Vec4::new(1.00, 1.00, 0.00, 0.90),
            StyleColor::NavHighlight => Vec4::new(0.26, 0.59, 0.98, 1.00),
            StyleColor::NavWindowingHighlight => Vec4::new(1.00, 1.00, 1.00, 0.70),
            StyleColor::NavWindowingDimBg => Vec4::new(0.80, 0.80, 0.80, 0.20),
            StyleColor::ModalWindowDimBg => Vec4::new(0.80, 0.80, 0.80, 0.35),
            StyleColor::Count => Vec4::zero(),
        }
    }
}

/// Complete ImGui style
#[derive(Debug, Clone, PartialEq)]
pub struct Style {
    /// Global alpha
    pub alpha: f32,
    /// Alpha multiplier for disabled items
    pub disabled_alpha: f32,
    /// Window padding
    pub window_padding: Vec2,
    /// Window rounding
    pub window_rounding: f32,
    /// Window border size
    pub window_border_size: f32,
    /// Minimum window size
    pub window_min_size: Vec2,
    /// Window title alignment
    pub window_title_align: Vec2,
    /// Child window rounding
    pub child_rounding: f32,
    /// Child window border size
    pub child_border_size: f32,
    /// Popup rounding
    pub popup_rounding: f32,
    /// Popup border size
    pub popup_border_size: f32,
    /// Frame padding
    pub frame_padding: Vec2,
    /// Frame rounding
    pub frame_rounding: f32,
    /// Frame border size
    pub frame_border_size: f32,
    /// Item spacing
    pub item_spacing: Vec2,
    /// Item inner spacing
    pub item_inner_spacing: Vec2,
    /// Indent spacing
    pub indent_spacing: f32,
    /// Cell padding
    pub cell_padding: Vec2,
    /// Scrollbar size
    pub scrollbar_size: f32,
    /// Scrollbar rounding
    pub scrollbar_rounding: f32,
    /// Grab minimum size
    pub grab_min_size: f32,
    /// Grab rounding
    pub grab_rounding: f32,
    /// Tab rounding
    pub tab_rounding: f32,
    /// Tab border size
    pub tab_border_size: f32,
    /// Tab bar border size
    pub tab_bar_border_size: f32,
    /// Tab bar overline size
    pub tab_bar_overline_size: f32,
    /// Table angled headers angle
    pub table_angled_headers_angle: f32,
    /// Table angled headers text align
    pub table_angled_headers_text_align: Vec2,
    /// Button text align
    pub button_text_align: Vec2,
    /// Selectable text align
    pub selectable_text_align: Vec2,
    /// Separator text border size
    pub separator_text_border_size: f32,
    /// Separator text align
    pub separator_text_align: Vec2,
    /// Separator text padding
    pub separator_text_padding: Vec2,
    /// Docking separator size
    pub docking_separator_size: f32,
    /// Colors
    pub colors: [Vec4; StyleColor::Count as usize],
}

impl Default for Style {
    fn default() -> Self {
        Self::dark()
    }
}

impl Style {
    /// Create a new style with default dark theme
    pub fn dark() -> Self {
        let mut style = Self {
            alpha: 1.0,
            disabled_alpha: 0.60,
            window_padding: Vec2::new(8.0, 8.0),
            window_rounding: 7.0,
            window_border_size: 1.0,
            window_min_size: Vec2::new(32.0, 32.0),
            window_title_align: Vec2::new(0.0, 0.5),
            child_rounding: 0.0,
            child_border_size: 1.0,
            popup_rounding: 0.0,
            popup_border_size: 1.0,
            frame_padding: Vec2::new(4.0, 3.0),
            frame_rounding: 0.0,
            frame_border_size: 0.0,
            item_spacing: Vec2::new(8.0, 4.0),
            item_inner_spacing: Vec2::new(4.0, 4.0),
            indent_spacing: 21.0,
            cell_padding: Vec2::new(4.0, 2.0),
            scrollbar_size: 14.0,
            scrollbar_rounding: 9.0,
            grab_min_size: 10.0,
            grab_rounding: 0.0,
            tab_rounding: 4.0,
            tab_border_size: 0.0,
            tab_bar_border_size: 1.0,
            tab_bar_overline_size: 2.0,
            table_angled_headers_angle: 35.0 * std::f32::consts::PI / 180.0,
            table_angled_headers_text_align: Vec2::new(0.5, 0.0),
            button_text_align: Vec2::new(0.5, 0.5),
            selectable_text_align: Vec2::new(0.0, 0.0),
            separator_text_border_size: 3.0,
            separator_text_align: Vec2::new(0.0, 0.5),
            separator_text_padding: Vec2::new(20.0, 4.0),
            docking_separator_size: 2.0,
            colors: [Vec4::zero(); StyleColor::Count as usize],
        };
        style.set_dark_colors();
        style
    }

    /// Create a new style with light theme
    pub fn light() -> Self {
        let mut style = Self::dark();
        style.set_light_colors();
        style
    }

    /// Create a new style with classic theme
    pub fn classic() -> Self {
        let mut style = Self::dark();
        style.set_classic_colors();
        style
    }

    /// Set dark theme colors
    pub fn set_dark_colors(&mut self) {
        for i in 0..StyleColor::Count as usize {
            self.colors[i] = StyleColor::default_color(unsafe { std::mem::transmute(i as u32) });
        }
    }

    /// Set light theme colors
    pub fn set_light_colors(&mut self) {
        for i in 0..StyleColor::Count as usize {
            self.colors[i] = StyleColor::light_color(unsafe { std::mem::transmute(i as u32) });
        }
    }

    /// Set classic theme colors
    pub fn set_classic_colors(&mut self) {
        self.set_dark_colors();
        // Classic theme modifications
        self.colors[StyleColor::WindowBg as usize] = Vec4::new(0.16, 0.16, 0.16, 1.00);
        self.colors[StyleColor::ChildBg as usize] = Vec4::new(0.00, 0.00, 0.00, 0.00);
        self.colors[StyleColor::PopupBg as usize] = Vec4::new(0.19, 0.19, 0.19, 0.92);
        self.colors[StyleColor::Border] = Vec4::new(0.43, 0.43, 0.50, 0.50);
        self.colors[StyleColor::FrameBg] = Vec4::new(0.16, 0.29, 0.48, 0.54);
        self.colors[StyleColor::TitleBg] = Vec4::new(0.04, 0.04, 0.04, 1.00);
        self.colors[StyleColor::TitleBgActive] = Vec4::new(0.16, 0.29, 0.48, 1.00);
        self.colors[StyleColor::MenuBarBg] = Vec4::new(0.14, 0.14, 0.14, 1.00);
    }

    /// Get color by index
    pub fn get_color(&self, idx: StyleColor) -> Vec4 {
        self.colors[idx as usize]
    }

    /// Set color by index
    pub fn set_color(&mut self, idx: StyleColor, color: Vec4) {
        self.colors[idx as usize] = color;
    }

    /// Get style var as float
    pub fn get_float(&self, var: StyleVar) -> f32 {
        match var {
            StyleVar::Alpha => self.alpha,
            StyleVar::DisabledAlpha => self.disabled_alpha,
            StyleVar::WindowRounding => self.window_rounding,
            StyleVar::WindowBorderSize => self.window_border_size,
            StyleVar::ChildRounding => self.child_rounding,
            StyleVar::ChildBorderSize => self.child_border_size,
            StyleVar::PopupRounding => self.popup_rounding,
            StyleVar::PopupBorderSize => self.popup_border_size,
            StyleVar::FrameRounding => self.frame_rounding,
            StyleVar::FrameBorderSize => self.frame_border_size,
            StyleVar::IndentSpacing => self.indent_spacing,
            StyleVar::ScrollbarSize => self.scrollbar_size,
            StyleVar::ScrollbarRounding => self.scrollbar_rounding,
            StyleVar::GrabMinSize => self.grab_min_size,
            StyleVar::GrabRounding => self.grab_rounding,
            StyleVar::TabRounding => self.tab_rounding,
            StyleVar::TabBorderSize => self.tab_border_size,
            StyleVar::TabBarBorderSize => self.tab_bar_border_size,
            StyleVar::TabBarOverlineSize => self.tab_bar_overline_size,
            StyleVar::TableAngledHeadersAngle => self.table_angled_headers_angle,
            StyleVar::SeparatorTextBorderSize => self.separator_text_border_size,
            StyleVar::DockingSeparatorSize => self.docking_separator_size,
            _ => 0.0,
        }
    }

    /// Get style var as Vec2
    pub fn get_vec2(&self, var: StyleVar) -> Vec2 {
        match var {
            StyleVar::WindowPadding => self.window_padding,
            StyleVar::WindowMinSize => self.window_min_size,
            StyleVar::WindowTitleAlign => self.window_title_align,
            StyleVar::FramePadding => self.frame_padding,
            StyleVar::ItemSpacing => self.item_spacing,
            StyleVar::ItemInnerSpacing => self.item_inner_spacing,
            StyleVar::CellPadding => self.cell_padding,
            StyleVar::TableAngledHeadersTextAlign => self.table_angled_headers_text_align,
            StyleVar::ButtonTextAlign => self.button_text_align,
            StyleVar::SelectableTextAlign => self.selectable_text_align,
            StyleVar::SeparatorTextAlign => self.separator_text_align,
            StyleVar::SeparatorTextPadding => self.separator_text_padding,
            _ => Vec2::zero(),
        }
    }

    /// Set style var as float
    pub fn set_float(&mut self, var: StyleVar, value: f32) {
        match var {
            StyleVar::Alpha => self.alpha = value,
            StyleVar::DisabledAlpha => self.disabled_alpha = value,
            StyleVar::WindowRounding => self.window_rounding = value,
            StyleVar::WindowBorderSize => self.window_border_size = value,
            StyleVar::ChildRounding => self.child_rounding = value,
            StyleVar::ChildBorderSize => self.child_border_size = value,
            StyleVar::PopupRounding => self.popup_rounding = value,
            StyleVar::PopupBorderSize => self.popup_border_size = value,
            StyleVar::FrameRounding => self.frame_rounding = value,
            StyleVar::FrameBorderSize => self.frame_border_size = value,
            StyleVar::IndentSpacing => self.indent_spacing = value,
            StyleVar::ScrollbarSize => self.scrollbar_size = value,
            StyleVar::ScrollbarRounding => self.scrollbar_rounding = value,
            StyleVar::GrabMinSize => self.grab_min_size = value,
            StyleVar::GrabRounding => self.grab_rounding = value,
            StyleVar::TabRounding => self.tab_rounding = value,
            StyleVar::TabBorderSize => self.tab_border_size = value,
            StyleVar::TabBarBorderSize => self.tab_bar_border_size = value,
            StyleVar::TabBarOverlineSize => self.tab_bar_overline_size = value,
            StyleVar::TableAngledHeadersAngle => self.table_angled_headers_angle = value,
            StyleVar::SeparatorTextBorderSize => self.separator_text_border_size = value,
            StyleVar::DockingSeparatorSize => self.docking_separator_size = value,
            _ => {}
        }
    }

    /// Set style var as Vec2
    pub fn set_vec2(&mut self, var: StyleVar, value: Vec2) {
        match var {
            StyleVar::WindowPadding => self.window_padding = value,
            StyleVar::WindowMinSize => self.window_min_size = value,
            StyleVar::WindowTitleAlign => self.window_title_align = value,
            StyleVar::FramePadding => self.frame_padding = value,
            StyleVar::ItemSpacing => self.item_spacing = value,
            StyleVar::ItemInnerSpacing => self.item_inner_spacing = value,
            StyleVar::CellPadding => self.cell_padding = value,
            StyleVar::TableAngledHeadersTextAlign => self.table_angled_headers_text_align = value,
            StyleVar::ButtonTextAlign => self.button_text_align = value,
            StyleVar::SelectableTextAlign => self.selectable_text_align = value,
            StyleVar::SeparatorTextAlign => self.separator_text_align = value,
            StyleVar::SeparatorTextPadding => self.separator_text_padding = value,
            _ => {}
        }
    }

    /// Scale all sizes by factor
    pub fn scale_all_sizes(&mut self, scale_factor: f32) {
        self.window_padding *= scale_factor;
        self.window_rounding *= scale_factor;
        self.window_min_size *= scale_factor;
        self.child_rounding *= scale_factor;
        self.popup_rounding *= scale_factor;
        self.frame_padding *= scale_factor;
        self.frame_rounding *= scale_factor;
        self.item_spacing *= scale_factor;
        self.item_inner_spacing *= scale_factor;
        self.indent_spacing *= scale_factor;
        self.cell_padding *= scale_factor;
        self.scrollbar_size *= scale_factor;
        self.scrollbar_rounding *= scale_factor;
        self.grab_min_size *= scale_factor;
        self.grab_rounding *= scale_factor;
        self.tab_rounding *= scale_factor;
        self.tab_bar_overline_size *= scale_factor;
        self.separator_text_border_size *= scale_factor;
        self.separator_text_padding *= scale_factor;
        self.docking_separator_size *= scale_factor;
    }
}

/// Style modification scope guard
#[derive(Debug)]
pub struct StyleMod<'a> {
    style: &'a mut Style,
    var: StyleVar,
    prev_float: f32,
    prev_vec2: Vec2,
    is_vec2: bool,
}

impl<'a> StyleMod<'a> {
    /// Create a new style modification
    pub fn new(style: &'a mut Style, var: StyleVar, value: f32) -> Self {
        let prev_float = style.get_float(var);
        style.set_float(var, value);
        Self {
            style,
            var,
            prev_float,
            prev_vec2: Vec2::zero(),
            is_vec2: false,
        }
    }

    /// Create a new style modification with Vec2
    pub fn new_vec2(style: &'a mut Style, var: StyleVar, value: Vec2) -> Self {
        let prev_vec2 = style.get_vec2(var);
        style.set_vec2(var, value);
        Self {
            style,
            var,
            prev_float: 0.0,
            prev_vec2,
            is_vec2: true,
        }
    }
}

impl<'a> Drop for StyleMod<'a> {
    fn drop(&mut self) {
        if self.is_vec2 {
            self.style.set_vec2(self.var, self.prev_vec2);
        } else {
            self.style.set_float(self.var, self.prev_float);
        }
    }
}

/// Color modification scope guard
#[derive(Debug)]
pub struct ColorMod<'a> {
    style: &'a mut Style,
    idx: StyleColor,
    prev_color: Vec4,
}

impl<'a> ColorMod<'a> {
    /// Create a new color modification
    pub fn new(style: &'a mut Style, idx: StyleColor, color: Vec4) -> Self {
        let prev_color = style.get_color(idx);
        style.set_color(idx, color);
        Self {
            style,
            idx,
            prev_color,
        }
    }
}

impl<'a> Drop for ColorMod<'a> {
    fn drop(&mut self) {
        self.style.set_color(self.idx, self.prev_color);
    }
}