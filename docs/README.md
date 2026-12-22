<div align="center">

# Dear ImRust

### A port of Dear ImGui to Rust

**Immediate mode GUI. Renderer agnostic. Written in Rust.**

[![Rust](https://img.shields.io/badge/Rust-1.75%2B-000000?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org)
[![License](https://img.shields.io/badge/License-MIT-000000?style=for-the-badge)](LICENSE)
[![Status](https://img.shields.io/badge/Status-In%20development-f59e0b?style=for-the-badge)](#project-status)
[![Backend](https://img.shields.io/badge/Vulkan%20%2B%20winit-AC162C?style=for-the-badge&logo=vulkan&logoColor=white)](#backends)

[Overview](#overview) •
[Status](#project-status) •
[Architecture](#architecture) •
[Getting started](#getting-started) •
[Roadmap](#roadmap) •
[Credits](#credits)

</div>

---

## Overview

**Dear ImRust** is a Rust port of [Dear ImGui](https://github.com/ocornut/imgui), the bloat-free immediate mode GUI library created by Omar Cornut. It brings the same programming model to Rust: you describe the interface every frame, and the library produces draw data that your renderer consumes.

It is aimed at **tools, debug overlays, editors and real-time applications**.

<table>
  <tr>
    <td width="33%" valign="top">
      <h3>Immediate mode</h3>
      Build the UI directly from your application state, with no widget tree to keep in sync.
    </td>
    <td width="33%" valign="top">
      <h3>Idiomatic Rust</h3>
      Builder patterns, typed bitflags and RAII guards for style and color changes.
    </td>
    <td width="33%" valign="top">
      <h3>Renderer agnostic</h3>
      The core emits vertex and index buffers. Platform and rendering live in separate crates.
    </td>
  </tr>
</table>

> [!IMPORTANT]
> Dear ImRust is **under active development**. The core infrastructure works, but built-in widgets (`button`, `slider`, `input_text` and others) are still stubs, and TrueType font rasterization is not implemented yet. It is not ready for production use.

---

## Project status

| Area | Progress | Detail |
|:-----|:---------|:-------|
| Core infrastructure | `██████████` **100%** | Architecture ported |
| Functionality | `███████░░░` **~70%** | High-level widgets pending |
| Backends | `██░░░░░░░░` **2 of 8** | winit and Vulkan |

<sub>Figures are the project's own estimates. Automated tests have not been written yet.</sub>

### Module breakdown

| Module | State | Notes |
|:-------|:-----:|:------|
| Context and window management | ✅ | Windows, focus, z-order, viewports, hooks |
| Configuration flags and keys | ✅ | Typed bitflags and the full `ImGuiKey` set |
| Style system | ✅ | 47 style variables, 55 colors, Dark / Light / Classic |
| Math | ✅ | `Vec2`, `Vec3`, `Vec4`, `Rect`, `Quat`, `Mat4` |
| Draw lists | ✅ | Rects, lines, circles, paths, images, draw data |
| Memory | ✅ | Custom allocators and allocation tracking |
| IO | 🟡 | Keyboard, mouse, clipboard (~95%) |
| Fonts | 🟡 | Atlas and glyph packing; **no TTF rasterization** |
| `Ui` layer | 🟡 | Windows, layout, ID stack, interaction, list clipper |
| Tables | 🟡 | Data structures and sorting; no layout or rendering |
| Docking | 🟡 | Data structures; layout algorithm pending |
| Built-in widgets | ⏳ | Stubs that return `false` or empty values |
| INI persistence | ⏳ | Stubs |

<sub>✅ Complete &nbsp;·&nbsp; 🟡 Partial &nbsp;·&nbsp; ⏳ Pending</sub>

---

## Architecture

```mermaid
flowchart TB
    App([Your application])

    subgraph Platform["Platform"]
        Winit[imgui-winit-support]
    end

    subgraph Core["imgui-core"]
        Ui[Context and Ui]
        Draw[Draw lists]
        Font[Font atlas]
        Ui --> Draw
        Font --> Draw
    end

    subgraph Render["Renderer"]
        Vulkan[imgui-vulkan-renderer]
    end

    App --> Ui
    Winit -- input --> Ui
    Draw -- draw data --> Vulkan
    Vulkan --> GPU([GPU])
```

### Workspace

| Crate | Purpose | State |
|:------|:--------|:-----:|
| `imgui-core` | Context, UI, drawing, fonts, tables, IO, math | 🟡 |
| `imgui-sys` | FFI bindings to the original C++ Dear ImGui | ✅ |
| `imgui-winit-support` | Platform backend | ✅ |
| `imgui-vulkan-renderer` | Vulkan renderer backend | ✅ |

### Backends

| Type | Available | Planned |
|:-----|:----------|:--------|
| Platform | winit | SDL3, GLFW, raw window handle |
| Renderer | Vulkan (dynamic rendering) | WGPU, Glium, DirectX 11/12, Metal, SDL3 GPU |

---

## Getting started

### Requirements

- Rust **1.75** or newer
- A GPU and driver with Vulkan and `VK_KHR_dynamic_rendering`

### Installation

The crates are not published on crates.io. Add them as Git dependencies:

```toml
[dependencies]
imgui-core = { git = "https://github.com/ale-ratalife/Dear-ImRust" }
imgui-winit-support = { git = "https://github.com/ale-ratalife/Dear-ImRust" }
imgui-vulkan-renderer = { git = "https://github.com/ale-ratalife/Dear-ImRust" }
```

### Build and run

```bash
git clone https://github.com/ale-ratalife/Dear-ImRust.git
cd Dear-ImRust

cargo build --workspace
cargo run --example basic -p examples
```

### Custom drawing

While built-in widgets are pending, you can draw your own elements with the low-level API:

```rust
use imgui_core::{StyleColor, Ui, Vec2};

fn accent_bar(ui: &mut Ui) {
    let pos = ui.get_cursor_screen_pos();
    let size = Vec2::new(240.0, 6.0);
    let color = ui.ctx.style.get_color(StyleColor::ButtonActive);

    if let Some(draw_list) = ui.get_draw_list_mut() {
        draw_list.add_rect_filled(pos, pos + size, color, 3.0);
    }

    ui.item_size(size);
}
```

---

## Dear ImGui vs. Dear ImRust

| Capability | Dear ImGui (C++) | Dear ImRust |
|:-----------|:----------------:|:-----------:|
| Core context and windows | ✅ | ✅ |
| Draw list primitives | ✅ | ✅ |
| Built-in widgets | ✅ | ⏳ |
| Font rasterization | ✅ | ⏳ |
| Tables | ✅ | 🟡 |
| Docking | ✅ | 🟡 |
| Multi-viewport | ✅ | 🟡 |
| Settings persistence | ✅ | ⏳ |
| Official backends | Many | 2 |

For a mature, complete library today, use the original [Dear ImGui](https://github.com/ocornut/imgui).

---

## Roadmap

**Phase 1: Usable UI**
- [ ] Built-in widgets, ported from `imgui_widgets.cpp`
- [ ] TrueType font rasterization

**Phase 2: Feature parity**
- [ ] Table layout and rendering
- [ ] Docking layout
- [ ] INI settings persistence

**Phase 3: Ecosystem**
- [ ] Text wrapping engine
- [ ] Full multi-viewport support
- [ ] Additional platform and renderer backends
- [ ] Unit and integration tests

---

## Contributing

Contributions are welcome. Widgets and font rasterization are the most valuable places to start.

1. Fork the repository and create a feature branch.
2. Run `cargo fmt` and `cargo check --workspace`.
3. Open a pull request describing what changed and why.

---

## Credits

**Dear ImGui** was created by [Omar Cornut (ocornut)](https://github.com/ocornut) and its [contributors](https://github.com/ocornut/imgui/graphs/contributors). The design, API concepts and programming model of this project come from their work. If Dear ImGui is useful to you, consider [supporting its development](https://github.com/ocornut/imgui/wiki/Funding).

**Dear ImRust** is developed by [Alejandro Téllez](https://github.com/ale-ratalife). It is an independent port, not affiliated with or endorsed by the Dear ImGui project.

## License

Released under the [MIT License](LICENSE). Dear ImGui is also distributed under the [MIT License](https://github.com/ocornut/imgui/blob/master/LICENSE.txt).

---

<div align="center">

**Dear ImRust** · Immediate mode, forged in Rust

</div>
