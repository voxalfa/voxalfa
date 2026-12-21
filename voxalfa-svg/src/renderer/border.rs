use voxalfa_core::ast::directives::{BlockStyle, BoxStyle, EdgeValues};

use crate::options::RenderOptions;

use super::collision::Rect;

#[derive(Debug, Clone)]
pub struct BorderBox {
    pub rect: Rect,
    pub widths: EdgeValues,
    pub color: String,
}

impl BorderBox {
    pub fn from_block(
        options: &RenderOptions,
        style: &BlockStyle,
        top: f32,
        content_height: f32,
    ) -> Self {
        let frame = &style.box_style;
        let left = options.page_margin.left + frame.margin.left;
        let width = frame.box_width(options.printable_width());
        let height = frame.box_height(content_height);

        let rect = Rect {
            left,
            right: left + width,
            top,
            bottom: top + height,
        };

        Self::new(rect, frame)
    }

    pub fn new(rect: Rect, style: &BoxStyle) -> Self {
        Self {
            rect,
            widths: style.border,
            color: style
                .border_color
                .clone()
                .unwrap_or_else(|| "#000000".to_string()),
        }
    }

    pub fn translate_y(&mut self, dy: f32) {
        self.rect.top += dy;
        self.rect.bottom += dy;
    }
}
