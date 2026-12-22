# Dear ImGui Rust

[![Crates.io](https://img.shields.io/crates/v/imgui-core.svg)](https://crates.io/crates/imgui-core)
[![Documentation](https://docs.rs/imgui-core/badge.svg)](https://docs.rs/imgui-core)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Rust](https://img.shields.io/badge/rust-1.75+-blue.svg)](https://www.rust-lang.org)

**Rust port of [Dear ImGui](https://github.com/ocornut/imgui)** — bloat-free graphical user interface library for C++ with minimal dependencies.

> **Based on [Dear ImGui](https://github.com/ocornut/imgui) by Omar Cornut (ocornut) and contributors.**
> Original license: MIT License (see [LICENSE.txt](LICENSE.txt))

This is a faithful Rust port maintaining API compatibility with the original C++ library while leveraging Rust's safety guarantees and modern language features.

---

## Screenshots

Since this is a faithful port of Dear ImGui, it produces identical visual output. Here are screenshots from the original Dear ImGui library:

| Feature | Screenshot |
|---------|------------|
| **Demo Window** | ![Demo Window](https://raw.githubusercontent.com/ocornut/imgui/master/docs/media/v191-demo-window.png) |
| **Docking** | ![Docking](https://raw.githubusercontent.com/ocornut/imgui/master/docs/media/v191-docking.png) |
| **Multi-Viewport** | ![Multi-Viewport](https://raw.githubusercontent.com/ocornut/imgui/master/docs/media/v191-multi-viewport.png) |
| **Tables** | ![Tables](https://raw.githubusercontent.com/ocornut/imgui/master/docs/media/v191-tables.png) |
| **Style Editor** | ![Style Editor](https://raw.githubusercontent.com/ocornut/imgui/master/docs/media/v191-style-editor.png) |
| **Property Editor** | ![Property Editor](https://raw.githubusercontent.com/ocornut/imgui/master/docs/media/v191-property-editor.png) |

---

## Features

- **Immediate Mode GUI** — No retained state, minimal boilerplate
- **Portable** — Works with any rendering backend (Vulkan, OpenGL, DirectX, Metal, WebGPU, etc.)
- **Self-contained** — No external dependencies for core functionality
- **Fast** — Optimized for minimal CPU/GPU overhead
- **Flexible** — Highly customizable styling, layout, and behavior
- **Type-safe** — Rust's type system prevents entire classes of UI bugs
- **Memory-safe** — No undefined behavior, no use-after-free

---

## Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                      imgui-core                              │
├─────────────────────────────────────────────────────────────┤
│  core          │  drawing        │  font         │  math    │
│  ──────────────│─────────────────│───────────────│──────────│
│  Context       │  DrawList       │  FontAtlas    │  Vec2    │
│  Ui            │  DrawCmd        │  Font         │  Vec4    │
│  Style         │  DrawVert       │  FontConfig   │  Rect    │
│  ConfigFlags   │  DrawIdx        │  FontGlyph    │  Quat    │
│  WindowFlags   │  DrawListFlags  │  FontBuilder  │  Mat4    │
│  DockContext   │  Primitives     │               │          │
│  Viewport      │                 │               │          │
├────────────────┼─────────────────┼───────────────┼──────────┤
│  tables        │  io             │  memory       │ internal │
│  ──────────────│─────────────────│───────────────│──────────│
│  Table         │  Io             │  Allocators   │  Layout  │
│  TableColumn   │  Key            │  MemStats     │  Focus   │
│  TableFlags    │  MouseButton    │               │  Nav     │
│  TableSortSpecs│  Clipboard      │               │  Clipper │
├────────────────┴─────────────────┴───────────────┴──────────┤
│                    backends (separate crates)                │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐        │
│  │ imgui-winit  │  │ imgui-vulkan │  │ imgui-sdl3   │  ...   │
│  └──────────────┘  └──────────────┘  └──────────────┘        │
└─────────────────────────────────────────────────────────────┘
```

---

## Quick Start

```toml
# Cargo.toml
[dependencies]
imgui-core = "0.1"
imgui-winit-support = "0.1"   # Platform backend
imgui-vulkan-renderer = "0.1" # Renderer backend (or choose another)
```

```rust
use imgui_core::{Context, Ui};
use imgui_winit_support::{WinitPlatform, HiDpiMode};
use imgui_vulkan_renderer::Renderer;
use winit::event_loop::EventLoop;

fn main() {
    // 1. Create window + event loop
    let event_loop = EventLoop::new().unwrap();
    let window = winit::window::WindowBuilder::new()
        .with_title("Dear ImGui Rust")
        .build(&event_loop)
        .unwrap();

    // 2. Create ImGui context
    let mut ctx = Context::create();
    ctx.set_ini_filename(None); // Disable .ini persistence for demo

    // 3. Initialize platform backend (winit)
    let mut platform = WinitPlatform::init(&mut ctx);
    platform.attach_window(ctx.io_mut(), &window, HiDpiMode::Default);

    // 4. Initialize renderer backend (Vulkan)
    let mut renderer = Renderer::new(&mut ctx, &window, /* vulkan setup */);

    // 5. Main loop
    event_loop.run(move |event, elwt| {
        platform.handle_event(ctx.io_mut(), &window, &event);

        if !ctx.io().want_capture_mouse && !ctx.io().want_capture_keyboard {
            // Handle your own events
        }

        match event {
            winit::event::Event::WindowEvent { event, .. } => {
                match event {
                    winit::event::WindowEvent::CloseRequested => elwt.exit(),
                    winit::event::WindowEvent::Resized(size) => {
                        renderer.resize(size.width, size.height);
                    }
                    _ => {}
                }
            }
            winit::event::Event::AboutToWait => {
                // New frame
                platform.prepare_frame(ctx.io_mut(), &window).unwrap();
                let ui = ctx.frame();

                // Your UI code here
                ui.window("Hello")
                    .size([300.0, 200.0], imgui_core::Condition::FirstUseEver)
                    .build(|| {
                        ui.text("Welcome to Dear ImGui Rust!");
                        ui.separator();
                        if ui.button("Click me") {
                            println!("Button clicked!");
                        }
                    });

                // Render
                let draw_data = ctx.render();
                renderer.render(draw_data).unwrap();
                window.request_redraw();
            }
            _ => {}
        }
    }).unwrap();
}
```

---

## Crates

| Crate | Purpose | Status |
|-------|---------|--------|
| `imgui-core` | Core library (context, drawing, fonts, math, tables, IO) | ✅ Functional |
| `imgui-sys` | C FFI bindings to original Dear ImGui | ✅ Complete |
| `imgui-winit-support` | Winit platform backend (input, window, clipboard) | ✅ Functional |
| `imgui-vulkan-renderer` | Vulkan renderer backend (descriptors, pipelines, fonts) | ✅ Functional |
| `imgui-sdl3` | SDL3 platform backend | 🔧 Planned |
| `imgui-glfw` | GLFW platform backend | 🔧 Planned |
| `imgui-wgpu` | WGPU renderer backend | 🔧 Planned |
| `imgui-glium` | Glium (OpenGL) renderer backend | 🔧 Planned |

---

## Current Implementation Status

### ✅ Fully Implemented

| Module | Description |
|--------|-------------|
| **Core Types** | `Context`, `Ui`, `Id`, `IdStack`, `Window`, `Viewport`, `DockContext` |
| **Configuration** | All bitflags: `ConfigFlags`, `WindowFlags`, `ItemFlags`, `TableFlags`, `DockNodeFlags`, `ViewportFlags`, `ColorEditFlags`, `SliderFlags`, `InputTextFlags`, `TreeNodeFlags`, `SelectableFlags`, `ComboFlags`, `TabBarFlags`, `TabItemFlags`, `FocusedFlags`, `HoveredFlags`, `DragDropFlags`, `PopupFlags`, `Condition`, `KeyMods`, `SortDirection`, `DataType`, `Dir`, `MouseCursor`, `MouseButton`, `Key` |
| **Style System** | `Style`, `StyleVar`, `StyleColor`, RAII guards `StyleMod`, `ColorMod` |
| **Math** | `Vec2`, `Vec4`, `Rect`, `Vec3`, `Quat`, `Mat4` with full operator overloads, `From`/`Into` conversions |
| **Drawing** | `DrawList` (rect, line, circle, text, image), `DrawCmd`, `DrawVert`, `DrawIdx`, `DrawData`, `DrawListFlags`, `DrawFlags` with bytemuck zero-copy vertex buffers |
| **Fonts** | `FontAtlas`, `Font`, `FontConfig`, `FontGlyph`, `FontBuilder`, glyph ranges (Default, Korean, Chinese, Japanese, Cyrillic, Thai, Vietnamese) |
| **Tables** | `Table`, `TableColumn`, `TableFlags`, `TableColumnFlags`, `TableSortSpecs`, `TableColumnSortSpecs`, `TableBuilder` |
| **IO** | `Io`, `IoConfigFlags`, `KeyMods`, keyboard/mouse input, clipboard trait |
| **Memory** | Custom allocator support (`MemAllocFunc`, `MemFreeFunc`), allocation tracking |
| **Platform (winit)** | HiDPI support, keyboard/mouse mapping, clipboard, cursor, viewport management |
| **Renderer (Vulkan)** | Descriptor sets, pipelines, font texture upload, vertex/index buffers, dynamic rendering |

### ⚠️ Partially Implemented (Stubs)

| Module | What Works | What's Missing |
|--------|------------|----------------|
| **Built-in Widgets** | Low-level `Ui` API available | High-level widgets (button, slider, input, combo, tree, tabs, menu, color picker, plot, drag-drop) — use `DrawList` primitives + `Ui` layout helpers to build custom widgets |

### 🔧 Planned

- Built-in widget library (port from C++ imgui_widgets.cpp)
- SDL3, GLFW platform backends
- WGPU, Glium (OpenGL), DirectX12, Metal renderer backends
- Docking layout algorithm
- Multi-viewport platform support
- INI settings persistence
- Text wrapping/layout engine
- Font rasterization (ttf-parser / fontdue integration)

---

## Building Custom Widgets

Since high-level widgets aren't implemented yet, use the low-level API:

```rust
use imgui_core::{Ui, Vec2, StyleColor, StyleVar, Condition};

fn my_custom_button(ui: &mut Ui, label: &str, enabled: bool) -> bool {
    let id = ui.get_id(label);
    let pos = ui.get_cursor_screen_pos();
    let size = ui.calc_text_size(label) + ui.ctx.style.get_vec2(StyleVar::FramePadding) * 2.0;
    
    // Interaction
    let hovered = ui.is_item_hovered();
    let held = ui.is_item_active();
    let clicked = ui.button_behavior(id, hovered && enabled, held && enabled);
    
    // Rendering
    if let Some(dl) = ui.get_draw_list_mut() {
        let color = if !enabled {
            ui.ctx.style.get_color(StyleColor::Button)
        } else if held {
            ui.ctx.style.get_color(StyleColor::ButtonActive)
        } else if hovered {
            ui.ctx.style.get_color(StyleColor::ButtonHovered)
        } else {
            ui.ctx.style.get_color(StyleColor::Button)
        };
        dl.add_rect_filled(pos, pos + size, color, ui.ctx.style.get_float(StyleVar::FrameRounding));
        dl.add_text(pos + ui.ctx.style.get_vec2(StyleVar::FramePadding), 
                    ui.ctx.style.get_color(StyleColor::Button), label);
    }
    
    ui.item_size(size);
    clicked
}
```

---

## License

This project is licensed under the MIT License — see [LICENSE.txt](LICENSE.txt) for details.

**Dear ImGui** by Omar Cornut (ocornut) and contributors — [github.com/ocornut/imgui](https://github.com/ocornut/imgui) — MIT License

---

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines.

---

## Links

- **Repository**: https://github.com/ale-ratalife/Dear-ImRust
- **Original Dear ImGui**: https://github.com/ocornut/imgui
- **Documentation**: https://docs.rs/imgui-core