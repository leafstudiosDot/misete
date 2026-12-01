use misete::window::{CanvasConfig, Viewport, ViewportTransform, WindowConfig};

fn main() {
    let window = WindowConfig::default();
    let canvas = CanvasConfig::default();

    let viewport = Viewport::new(1024.0, 760.0);

    let transform = ViewportTransform::calculate(&canvas, &viewport);

    println!(
        "Window: {} x {}",
        window.initial_width, window.initial_height
    );
    println!("Minimum: {} x {}", window.min_width, window.min_height);
    println!("Canvas: {:?}", canvas.logical_size);
    println!("Scale mode: {:?}", canvas.scale_mode);
    println!("Scale: {} x {}", transform.scale_x, transform.scale_y);
    println!("Offset: {:?}", transform.offset);
}
