use std::fmt::Write;

use voxalfa_core::data_types::Touch;

use crate::{
    error::Result,
    fonts::Fonts,
    model::{MarkerGlyph, TextUnderline},
    symbols::{
        FERMATA_GROUP, FERMATA_HEIGHT, FERMATA_WIDTH, MARCATO_HEIGHT, MARCATO_PATH, MARCATO_WIDTH,
        SEGNO_HEIGHT_SCALE, SEGNO_PATH, SEGNO_PATH_TRANSFORM, STACCATO_PATH, STACCATO_SIZE,
    },
};

use crate::renderer::{constants::*, geometry::segno_width};

#[derive(Debug, Clone, Copy, Default)]
pub struct Text<'a> {
    pub x: f32,
    pub y: f32,
    pub text: &'a str,
    pub class: &'a str,
    pub anchor: &'a str,
    pub underline: Option<TextUnderline>,
    pub data_note: Option<&'a str>,
}

pub fn emit_text(svg: &mut String, text: &Text<'_>) -> Result<()> {
    let data_note = text
        .data_note
        .map(|value| format!(r#" data-note="{}""#, xml_escape(value)))
        .unwrap_or_default();

    writeln!(
        svg,
        r#"<text x="{:.2}" y="{:.2}" text-anchor="{}" class="{}"{}>{}</text>"#,
        text.x,
        text.y,
        text.anchor,
        text.class,
        data_note,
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

pub fn emit_segno(svg: &mut String, x: f32, baseline: f32, fonts: &Fonts) -> Result<()> {
    let line_height = fonts.label.mark.line_height();
    let height = line_height * SEGNO_HEIGHT_SCALE;
    let scale = height / SEGNO_SCALE;
    let left = x - segno_width(fonts) / 2.0;
    let top = baseline - fonts.label.mark.ascent() + (line_height - height) / 2.0;

    writeln!(
        svg,
        r##"<g class="marker marker-segno" transform="translate({left:.2} {top:.2}) scale({scale:.4})"><path transform="{SEGNO_PATH_TRANSFORM}" d="{SEGNO_PATH}" fill="#333333"/></g>"##,
    )?;

    Ok(())
}

pub fn emit_touch(
    svg: &mut String,
    glyph: &MarkerGlyph,
    x: f32,
    baseline: f32,
    fonts: &Fonts,
) -> Result<()> {
    let size = fonts.touch.size() * TOUCH_SYMBOL_SCALE;
    let bottom = baseline - TOUCH_OFFSET;

    match glyph {
        MarkerGlyph::Touch(Touch::Staccato) => {
            let width = size * STACCATO_WIDTH_SCALE;
            let scale = width / STACCATO_SIZE;
            let left = x - width / 2.0;
            let top = bottom - width;

            writeln!(
                svg,
                r##"<g class="touch-fill touch-staccato" transform="translate({left:.2} {top:.2}) scale({scale:.4})"><path d="{STACCATO_PATH}"/></g>"##,
            )?;
        }
        MarkerGlyph::Touch(Touch::Marcato) => {
            let width = size * MARCATO_WIDTH_SCALE;
            let height = width * MARCATO_HEIGHT / MARCATO_WIDTH;
            let scale = width / MARCATO_WIDTH;
            let left = x - width / 2.0;
            let top = bottom - height;

            writeln!(
                svg,
                r##"<g class="touch-fill touch-marcato" transform="translate({left:.2} {top:.2}) scale({scale:.4})"><path d="{MARCATO_PATH}"/></g>"##,
            )?;
        }
        MarkerGlyph::Touch(Touch::Fermata) => {
            let width = size * FERMATA_WIDTH_SCALE;
            let height = width * FERMATA_HEIGHT / FERMATA_WIDTH;
            let scale = width / FERMATA_WIDTH;
            let left = x - width / 2.0;
            let top = bottom - height;

            writeln!(
                svg,
                r##"<g class="touch-fermata" transform="translate({left:.2} {top:.2}) scale({scale:.4})">{FERMATA_GROUP}</g>"##,
            )?;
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
