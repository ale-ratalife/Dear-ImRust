//! Basic example for Dear ImRust

use imgui_core::{Context, Ui};
use imgui_winit_support::{WinitPlatform, HiDpiMode};
use winit::{
    event::{Event, WindowEvent},
    event_loop::EventLoop,
    window::WindowBuilder,
    dpi::LogicalSize,
};

fn main() {
    // Create event loop
    let event_loop = EventLoop::new().unwrap();

    // Create window
    let window = WindowBuilder::new()
        .with_title("Dear ImRust - Basic Example")
        .with_inner_size(LogicalSize::new(1280.0, 720.0))
        .build(&event_loop)
        .unwrap();

    // Create ImGui context
    let mut ctx = Context::create();
    ctx.set_ini_filename(None); // Disable .ini file saving

    // Set up platform backend
    let mut platform = WinitPlatform::init(&mut ctx);
    platform.attach_window(ctx.io_mut(), &window, HiDpiMode::Rounded);

    // Build font atlas
    ctx.font_atlas_mut().build();

    // For now, just print success
    println!("Dear ImRust initialized successfully!");
    println!("Window created: {}x{}", 1280, 720);
    println!("Font atlas built: {}x{}",
        ctx.font_atlas().tex_width,
        ctx.font_atlas().tex_height);

    // Main loop
    let _ = event_loop.run(move |event, elwt| {
        platform.handle_event(ctx.io_mut(), &window, &event);

        match event {
            Event::WindowEvent {
                event: WindowEvent::RedrawRequested,
                ..
            } => {
                // New frame
                ctx.new_frame();

                let ui = ctx.frame();

                // Demo window
                ui.window("Hello, Dear ImRust!")
                    .size([400.0, 300.0], imgui_core::Condition::FirstUseEver)
                    .build(|| {
                        ui.text("Welcome to Dear ImRust!");
                        ui.separator();

                        ui.text("This is a basic example showing:");
                        ui.bullet_text("Window creation");
                        ui.bullet_text("Text rendering");
                        ui.bullet_text("Basic layout");
                        ui.bullet_text("Button interaction");

                        ui.separator();

                        if ui.button("Click Me!") {
                            println!("Button clicked!");
                        }

                        ui.same_line(0.0, 10.0);

                        if ui.small_button("Small Button") {
                            println!("Small button clicked!");
                        }

                        ui.spacing();

                        let mut value = 0.5;
                        ui.text("Slider:");
                        ui.same_line(0.0, 10.0);
                        // ui.slider_float("##slider", &mut value, 0.0, 1.0);

                        ui.spacing();

                        let mut text = String::from("Edit me...");
                        ui.text("Input:");
                        ui.same_line(0.0, 10.0);
                        // ui.input_text("##input", &mut text);
                    });

                // Render
                ctx.end_frame();
                let _draw_data = ctx.render();

                // In a real app, you would render draw_data here
                window.pre_present_notify();
            }
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                elwt.exit();
            }
            _ => {}
        }
    });
}