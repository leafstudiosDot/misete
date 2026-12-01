use misete::window::{CanvasConfig, WindowConfig, run_native};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let window_config = WindowConfig::default();
    let canvas_config = CanvasConfig::default();

    run_native(window_config, canvas_config)
}
