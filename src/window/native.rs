use std::error::Error;

use winit::{
    application::ApplicationHandler,
    dpi::LogicalSize,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    window::{Window, WindowId},
};

use super::config::{CanvasConfig, WindowConfig};
use super::scaling::ViewportTransform;
use super::viewport::Viewport;

struct NativeApp {
    window_config: WindowConfig,
    canvas_config: CanvasConfig,

    window: Option<Window>,
    transform: Option<ViewportTransform>,

    startup_error: Option<String>,
}

impl NativeApp {
    fn new(window_config: WindowConfig, canvas_config: CanvasConfig) -> Self {
        Self {
            window_config,
            canvas_config,
            window: None,
            transform: None,
            startup_error: None,
        }
    }

    fn update_viewport_transform(&mut self) {
        let Some(window) = self.window.as_ref() else {
            return;
        };

        // Winit reports the inner window size in physical pixels.
        let physical_size = window.inner_size();

        // Account for high-DPI displays.
        let device_pixel_ratio = window.scale_factor() as f32;

        // Convert physical dimensions to logical screen dimensions.
        let viewport = Viewport::new(
            physical_size.width as f32 / device_pixel_ratio,
            physical_size.height as f32 / device_pixel_ratio,
        )
        .with_device_pixel_ratio(device_pixel_ratio);

        // Calculate how the logical canvas fits in the viewport.
        let transform = ViewportTransform::calculate(&self.canvas_config, &viewport);

        self.transform = Some(transform);

        println!("Viewport: {:.0} x {:.0}", viewport.width, viewport.height);

        println!("Device pixel ratio: {:.2}", viewport.device_pixel_ratio);

        println!(
            "Canvas scale: {:.3} x {:.3}",
            transform.scale_x, transform.scale_y
        );

        println!(
            "Canvas offset: ({:.1}, {:.1})",
            transform.offset.x, transform.offset.y
        );

        println!("------------------------------");
    }
}

impl ApplicationHandler for NativeApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        // Avoid creating duplicate windows.
        if self.window.is_some() {
            return;
        }

        let attributes = Window::default_attributes()
            .with_title(self.window_config.title.clone())
            .with_inner_size(LogicalSize::new(
                f64::from(self.window_config.initial_width),
                f64::from(self.window_config.initial_height),
            ))
            .with_min_inner_size(LogicalSize::new(
                f64::from(self.window_config.min_width),
                f64::from(self.window_config.min_height),
            ))
            .with_resizable(self.window_config.resizable);

        match event_loop.create_window(attributes) {
            Ok(window) => {
                println!("Misete native window created.");

                self.window = Some(window);

                // Calculate initial canvas scaling.
                self.update_viewport_transform();
            }

            Err(error) => {
                self.startup_error = Some(error.to_string());

                eprintln!("Failed to create Misete window: {error}");

                event_loop.exit();
            }
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        // Ignore events from windows not owned by this application.
        if self.window.as_ref().map(|window| window.id()) != Some(window_id) {
            return;
        }

        match event {
            WindowEvent::CloseRequested => {
                println!("Closing Misete window.");

                event_loop.exit();
            }

            WindowEvent::Resized(_) => {
                println!("Window resized.");

                self.update_viewport_transform();
            }

            WindowEvent::ScaleFactorChanged { .. } => {
                println!("Display scale factor changed.");

                self.update_viewport_transform();
            }

            _ => {}
        }
    }
}

/// Starts a native Misete desktop window.
pub fn run_native(
    window_config: WindowConfig,
    canvas_config: CanvasConfig,
) -> Result<(), Box<dyn Error>> {
    let event_loop = EventLoop::new()?;

    // Wait for events instead of continuously using CPU.
    event_loop.set_control_flow(ControlFlow::Wait);

    let mut app = NativeApp::new(window_config, canvas_config);

    event_loop.run_app(&mut app)?;

    if let Some(error) = app.startup_error {
        return Err(std::io::Error::other(error).into());
    }

    Ok(())
}
