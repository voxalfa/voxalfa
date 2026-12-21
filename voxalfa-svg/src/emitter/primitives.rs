use std::fmt::Write;

use voxalfa_core::data_types::Touch;

use crate::{
    error::Result,
    fonts::Fonts,
    model::{MarkerGlyph, TextUnderline},
    renderer::border::BorderBox,
};

use crate::glyph::{fermata, marcato, segno, staccato};

use crate::renderer::{
    constants::*,
    geometry::{segno_height, segno_width, touch_width},
};

#[derive(Debug, Clone, Copy, Default)]
pub struct Text<'a> {
    pub x: f32,
    pub y: f32,
    pub text: &'a str,
    pub class: &'a str,
    pub anchor: &'a str,
    pub underline: Option<TextUnderline>,
    pub data_note: Option<&'a str>,
    pub data_section: Option<usize>,
}

pub fn emit_text(svg: &mut String, text: &Text<'_>) -> Result<()> {
    let data_note = text
        .data_note
        .map(|value| format!(r#" data-note="{}""#, xml_escape(value)))
        .unwrap_or_default();

    let data_section = text
        .data_section
        .map(|value| format!(r#" data-section="{value}""#))
        .unwrap_or_default();

    writeln!(
        svg,
        r#"<text x="{:.2}" y="{:.2}" text-anchor="{}" class="{}"{}{}>{}</text>"#,
        text.x,
        text.y,
        text.anchor,
        text.class,
        data_note,
        data_section,
        xml_escape(text.text),
    )?;

    if let Some(underline) = text.underline {
        let (x1, x2) = match text.anchor {
            "middle" => (
                text.x - underline.width / 2.0,
                text.x + underline.width / 2.0,
            ),
            "end" => (text.x - underline.width, text.x),
            _ => (text.x, text.x + underline.width),
        };

        emit_underline(
            svg,
            x1,
            text.y + underline.offset,
            x2,
            text.y + underline.offset,
            underline.thickness,
        )?;
    }

    Ok(())
}

pub fn emit_line(svg: &mut String, x1: f32, y1: f32, x2: f32, y2: f32, class: &str) -> Result<()> {
    writeln!(
        svg,
        r#"<line x1="{x1:.2}" y1="{y1:.2}" x2="{x2:.2}" y2="{y2:.2}" class="{class}"/>"#,
    )?;

    Ok(())
}

pub fn emit_border(svg: &mut String, border: &BorderBox, offset_y: f32) -> Result<()> {
    let BorderBox {
        rect,
        widths,
        color,
    } = border;
    let x = rect.left;
    let y = rect.top + offset_y;
    let width = rect.right - rect.left;
    let height = rect.bottom - rect.top;
    let mut path = String::new();

    if widths.top > 0.0 {
        write!(
            path,
            "M{x:.2} {y:.2}h{width:.2}v{:.2}h-{width:.2}z",
            widths.top
        )?;
    }

    if widths.bottom > 0.0 {
        let bottom = y + height - widths.bottom;
        write!(
            path,
            "M{x:.2} {bottom:.2}h{width:.2}v{:.2}h-{width:.2}z",
            widths.bottom
        )?;
    }

    let side_height = height - widths.top - widths.bottom;

    if side_height > 0.0 {
        if widths.left > 0.0 {
            write!(
                path,
                "M{x:.2} {:.2}v{side_height:.2}h{:.2}v-{side_height:.2}z",
                y + widths.top,
                widths.left
            )?;
        }

        if widths.right > 0.0 {
            let right = x + width - widths.right;
            write!(
                path,
                "M{right:.2} {:.2}v{side_height:.2}h{:.2}v-{side_height:.2}z",
                y + widths.top,
                widths.right
            )?;
        }
    }

    if !path.is_empty() {
        writeln!(
            svg,
            r#"<path d="{path}" fill="{}" class="border"/>"#,
            xml_escape(color),
        )?;
    }

    Ok(())
}

pub fn emit_underline(
    svg: &mut String,
    x1: f32,
    y1: f32,
    x2: f32,
    y2: f32,
    width: f32,
) -> Result<()> {
    writeln!(
        svg,
        r#"<line x1="{x1:.2}" y1="{y1:.2}" x2="{x2:.2}" y2="{y2:.2}" class="underline" stroke-width="{width:.2}"/>"#,
    )?;

    Ok(())
}

#[derive(Debug, Clone, Copy)]
pub enum BraceSide {
    Left,
    Right,
}

pub fn emit_brace(
    svg: &mut String,
    center_x: f32,
    top: f32,
    bottom: f32,
    half_width: f32,
    side: BraceSide,
) -> Result<()> {
    let height = (bottom - top).max(0.0);
    let middle = top + height * BRACE_MIDDLE;
    let x = center_x;
    let w = half_width;
    let hook = (height * BRACE_HOOK)
        .min(w * BRACE_HOOK_MAX)
        .max(BRACE_HOOK_MIN);
    let cusp = hook.min((height * BRACE_MIDDLE - hook).max(0.0));

    let dir = match side {
        BraceSide::Left => 1.0,
        BraceSide::Right => -1.0,
    };

    let tip = x + dir * w;
    let cusp_x = x - dir * w;
    let top_hook = top + hook;
    let upper_cusp = middle - cusp;
    let lower_cusp = middle + cusp;
    let bottom_hook = bottom - hook;

    let path = format!(
        "M {tip:.2} {top:.2} \
         Q {x:.2} {top:.2} {x:.2} {top_hook:.2} \
         L {x:.2} {upper_cusp:.2} \
         Q {x:.2} {middle:.2} {cusp_x:.2} {middle:.2} \
         Q {x:.2} {middle:.2} {x:.2} {lower_cusp:.2} \
         L {x:.2} {bottom_hook:.2} \
         Q {x:.2} {bottom:.2} {tip:.2} {bottom:.2}"
    );

    writeln!(svg, r#"<path d="{path}" class="brace"/>"#)?;

    Ok(())
}

pub fn emit_segno(
    svg: &mut String,
    left: f32,
    baseline: f32,
    fonts: &Fonts,
    index: u8,
) -> Result<()> {
    let width = segno_width(fonts);
    let height = segno_height(fonts);
    let superscript_font = &fonts.label.script;
    let top = baseline - height;

    writeln!(svg, "{}", segno(left, top, width))?;

    if index > 0 {
        let node = Text {
            x: left + width + SUPERSCRIPT_GAP,
            y: top + superscript_font.ascent(),
            text: &index.to_string(),
            class: "superscript-text",
            anchor: "start",
            ..Default::default()
        };

        emit_text(svg, &node)?;
    }

    Ok(())
}

pub fn emit_touch(
    svg: &mut String,
    glyph: &MarkerGlyph,
    x: f32,
    baseline: f32,
    fonts: &Fonts,
) -> Result<()> {
    let width = touch_width(glyph, fonts);

    match glyph {
        MarkerGlyph::Touch(Touch::Staccato) => {
            writeln!(svg, "{}", staccato(x, baseline, width))?;
        }
        MarkerGlyph::Touch(Touch::Marcato) => {
            writeln!(svg, "{}", marcato(x, baseline, width))?;
        }
        MarkerGlyph::Touch(Touch::Fermata) => {
            writeln!(svg, "{}", fermata(x, baseline, width))?;
        }
        _ => {}
    }

    Ok(())
}

fn xml_escape(input: &str) -> String {
    let mut escaped = String::with_capacity(input.len());

    for ch in input.chars() {
        match ch {
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '&' => escaped.push_str("&amp;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&apos;"),
            _ => escaped.push(ch),
        }
    }

    escaped
}
