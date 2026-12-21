use crate::{error::Result, renderer::rows::RowLayout};

use super::primitives::{Text, emit_border, emit_text};

pub fn emit_rows(svg: &mut String, rows: &RowLayout, origin_y: f32) -> Result<()> {
    for border in &rows.borders {
        emit_border(svg, border, origin_y)?;
    }

    for line in &rows.lines {
        let text = Text {
            x: line.x,
            y: origin_y + line.y,
            text: &line.text,
            class: &line.class,
            anchor: line.anchor.as_str(),
            underline: line.underline,
            ..Default::default()
        };

        emit_text(svg, &text)?;
    }

    Ok(())
}
