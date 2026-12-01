use crate::core::geometry::Size;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CanvasScaleMode {
    Contain,
    Cover,
    Stretch,
    Fixed,
}

#[derive(Debug, Clone, PartialEq)]
pub struct WindowConfig {
    pub title: String,
    pub initial_width: u32,
    pub initial_height: u32,
    pub min_width: u32,
    pub min_height: u32,
    pub resizable: bool,
}

impl Default for WindowConfig {
    fn default() -> Self {
        Self {
            title: "Misete".into(),
            initial_width: 1280,
            initial_height: 800,
            min_width: 1024,
            min_height: 760,
            resizable: true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CanvasConfig {
    pub logical_size: Size,
    pub scale_mode: CanvasScaleMode,
}

impl Default for CanvasConfig {
    fn default() -> Self {
        Self {
            logical_size: Size::new(1280.0, 720.0),
            scale_mode: CanvasScaleMode::Contain,
        }
    }
}
