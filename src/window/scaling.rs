use crate::core::geometry::{Size, Vec2};

use super::config::{CanvasConfig, CanvasScaleMode};
use super::viewport::Viewport;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewportTransform {
    pub scale_x: f32,
    pub scale_y: f32,
    pub offset: Vec2,
    pub logical_size: Size,
}

impl ViewportTransform {
    pub fn calculate(canvas: &CanvasConfig, viewport: &Viewport) -> Self {
        let logical = canvas.logical_size;

        if logical.width <= 0.0
            || logical.height <= 0.0
            || viewport.width <= 0.0
            || viewport.height <= 0.0
        {
            return Self {
                scale_x: 0.0,
                scale_y: 0.0,
                offset: Vec2::ZERO,
                logical_size: logical,
            };
        }

        let ratio_x = viewport.width / logical.width;
        let ratio_y = viewport.height / logical.height;

        let (scale_x, scale_y) = match canvas.scale_mode {
            CanvasScaleMode::Contain => {
                let scale = ratio_x.min(ratio_y);
                (scale, scale)
            }
            CanvasScaleMode::Cover => {
                let scale = ratio_x.max(ratio_y);
                (scale, scale)
            }
            CanvasScaleMode::Stretch => (ratio_x, ratio_y),
            CanvasScaleMode::Fixed => (1.0, 1.0),
        };

        let rendered_width = logical.width * scale_x;
        let rendered_height = logical.height * scale_y;

        let offset = Vec2::new(
            (viewport.width - rendered_width) / 2.0,
            (viewport.height - rendered_height) / 2.0,
        );

        Self {
            scale_x,
            scale_y,
            offset,
            logical_size: logical,
        }
    }

    pub fn logical_to_viewport(&self, point: Vec2) -> Vec2 {
        Vec2::new(
            point.x * self.scale_x + self.offset.x,
            point.y * self.scale_y + self.offset.y,
        )
    }

    pub fn viewport_to_logical(&self, point: Vec2) -> Option<Vec2> {
        if self.scale_x <= 0.0 || self.scale_y <= 0.0 {
            return None;
        }

        let logical = Vec2::new(
            (point.x - self.offset.x) / self.scale_x,
            (point.y - self.offset.y) / self.scale_y,
        );

        if logical.x < 0.0
            || logical.y < 0.0
            || logical.x > self.logical_size.width
            || logical.y > self.logical_size.height
        {
            return None;
        }

        Some(logical)
    }
}
