use crate::{error::Result, options::RenderOptions, renderer::header::HeaderLayout};

use super::primitives::{Text, emit_text};

pub fn emit_header(
    svg: &mut String,
    header: &HeaderLayout,
    options: &RenderOptions,
    offset_y: f32,
) -> Result<()> {
    for line in &header.lines {
        let text = Text {
            x: line.x,
            y: options.page_margin.top + offset_y + line.y,
            text: &line.text,
            class: &line.class,
            anchor: line.anchor.as_str(),
            underline: line.underline,
        };

        emit_text(svg, &text)?;
    }

    Ok(())
}
