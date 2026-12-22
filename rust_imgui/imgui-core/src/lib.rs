//! # Dear ImGui Rust
//!
//! Rust port of **Dear ImGui** - bloat-free graphical user interface library for C++ with minimal dependencies.
//!
//! Based on [Dear ImGui](https://github.com/ocornut/imgui) by Omar Cornut (ocornut) and contributors.
//! Original license: MIT License (see LICENSE.txt)
//!
//! This is a faithful Rust port maintaining API compatibility with the original C++ library
//! while leveraging Rust's safety guarantees and modern language features.
//!
//! ## Features
//!
//! - **Immediate Mode GUI**: No retained state, minimal boilerplate
//! - **Portable**: Works with any rendering backend (Vulkan, OpenGL, DirectX, Metal, WebGPU, etc.)
//! - **Self-contained**: No external dependencies for core functionality
//! - **Fast**: Optimized for minimal CPU/GPU overhead
//! - **Flexible**: Highly customizable styling, layout, and behavior
//!
//! ## Quick Start
//!
//! ```rust,no_run
//! use imgui_core::{Context, Ui};
//!
//! let mut ctx = Context::create();
//! let ui = ctx.frame();
//!
//! ui.window("Hello, World!")
//!     .build(|| {
//!         ui.text("Welcome to Dear ImGui Rust!");
//!         if ui.button("Click me") {
//!             println!("Button clicked!");
//!         }
//!     });
//! ```
//!
//! ## Modules
//!
//! - [`core`] - Core types and context management
//! - [`drawing`] - Draw list and primitive rendering
//! - [`tables`] - Table/layout system
//! - [`io`] - Input/Output handling
//! - [`font`] - Font atlas and text rendering
//! - [`math`] - Math utilities (Vec2, Vec4, Rect, etc.)
//! - [`memory`] - Memory allocation utilities
//! - [`internal`] - Internal implementation details
//!
//! > **Note**: Built-in widgets (buttons, inputs, sliders, etc.) are not yet implemented.
//! > Use the low-level [`Ui`] API with [`DrawList`] primitives to build custom widgets.

#![cfg_attr(not(feature = "std"), no_std)]
#![warn(missing_docs)]
#![deny(unsafe_op_in_unsafe_fn)]

extern crate alloc;

pub mod core;
pub mod drawing;
pub mod tables;
pub mod io;
pub mod font;
pub mod math;
pub mod memory;
pub mod internal;

// Re-export core types for convenience
pub use core::{
    Context, Ui, ConfigFlags, BackendFlags, StyleVar, StyleColor,
    WindowFlags, ChildFlags, ItemFlags, InputTextFlags, TreeNodeFlags,
    SelectableFlags, ComboFlags, TabBarFlags, TabItemFlags,
    FocusedFlags, HoveredFlags, DockNodeFlags, DragDropFlags,
    Key, MouseButton, MouseCursor, Dir, SortDirection,
    DataType, SliderFlags, ColorEditFlags, PopupFlags,
    ViewportFlags, WindowClass, DockContext,
};

pub use drawing::{DrawList, DrawCmd, DrawVert, DrawIdx, DrawFlags, DrawListFlags};
pub use tables::*;
pub use io::{Io, IoConfigFlags, KeyMods};
pub use font::{FontAtlas, Font, FontConfig, FontGlyph, FontBuilder};
pub use math::{Vec2, Vec4, Rect, Quat, Mat4};
pub use memory::{MemAllocFunc, MemFreeFunc, ImGuiMemAllocInfo};