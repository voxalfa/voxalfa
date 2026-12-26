use std::fmt::Write;

use base64::{Engine, engine::general_purpose::STANDARD};
use voxalfa_core::ast::directives::{ElementStyle, FontStretch};

use crate::{
    error::Result,
    fonts::{FontMetrics, Fonts},
    options::RenderOptions,
};

use crate::renderer::constants::*;

pub fn emit_defs(svg: &mut String, fonts: &Fonts, options: &RenderOptions) -> Result<()> {
    writeln!(svg, "<defs>\n  <style>")?;

    writeln!(
        svg,
        "    svg {{\n      background: #ffffff;\n    }}\n\n    text {{\n      fill: #1a1a1a;\n    }}"
    )?;

    emit_font_faces(svg, fonts, options.encode_font)?;
    emit_font_rules(svg, fonts, options)?;
    emit_symbol_styles(svg, options)?;

    Ok(())
}

fn emit_font_faces(svg: &mut String, fonts: &Fonts, encode_font: bool) -> Result<()> {
    if encode_font {
        for face in &fonts.faces {
            let style = if face.italic { "italic" } else { "normal" };
            let data = STANDARD.encode(face.data.as_ref());

            writeln!(svg, "    @font-face {{")?;
            writeln!(svg, "      font-family: '{}';", face.family)?;
            writeln!(
                svg,
                "      src: url('data:font/ttf;base64,{data}') format('truetype');"
            )?;
            writeln!(svg, "      font-weight: {};", face.weight)?;

            if let Some(stretch) = stretch_css(face.stretch) {
                writeln!(svg, "      font-stretch: {stretch};")?;
            }

            writeln!(svg, "      font-style: {style};")?;
            writeln!(svg, "    }}")?;
        }
    }

    Ok(())
}

fn emit_font_rules(svg: &mut String, fonts: &Fonts, options: &RenderOptions) -> Result<()> {
    let text = &fonts.text;
    let label = &fonts.label;
    let styles = &options.elements;
    let serif = "serif";
    let symbols = "'Noto Sans Symbols', serif";

    let rules = [
        (".note-text", &text.note, serif, &styles.note),
        (".voice-label", &label.voice, serif, &styles.voice_label),
        (".divider-text", &text.divider, serif, &styles.divider),
        (".octave-text", &text.octave, serif, &styles.octave),
        (".superscript-text", &label.script, serif, &styles.script),
        (".bridge-text", &text.note2, serif, &styles.note2),
        (".bridge-octave-text", &text.octave2, serif, &styles.octave2),
        (".lyrics-text", &text.lyric, serif, &styles.lyrics),
        (".title-text", &text.title, serif, &styles.title),
        (".author-text", &text.author, serif, &styles.author),
        (".composer-text", &text.composer, serif, &styles.composer),
        (".arranger-text", &text.arranger, serif, &styles.arranger),
        (".header-text", &text.header, serif, &styles.header),
        (".key-text", &text.key, symbols, &styles.key),
        (".time-text", &text.time, serif, &styles.time),
        (".meter-text", &text.meter, serif, &styles.meter),
        (".key-label", &label.key, symbols, &styles.key_label),
        (".jump-label", &label.jump, serif, &styles.jump),
        (".tempo-label", &label.tempo, serif, &styles.tempo),
        (".bpm-label", &label.bpm, serif, &styles.bpm),
        (".mark-label", &label.mark, serif, &styles.mark),
        (".dynamic-label", &label.dynamic, serif, &styles.dynamic),
        (".time-label", &label.time, serif, &styles.time_label),
        (".volta-label", &label.volta, serif, &styles.volta),
        (".footer-text", &text.footer, serif, &styles.footer),
    ];

    for (selector, font, fallback, style) in rules {
        font_rule(svg, selector, font, style, fallback)?;
    }

    for (name, font) in &fonts.custom {
        if let Some(style) = styles.custom.get(name) {
            font_rule(svg, &format!(".{name}"), font, style, serif)?;
        }
    }

    Ok(())
}

fn emit_symbol_styles(svg: &mut String, options: &RenderOptions) -> Result<()> {
    writeln!(
        svg,
        r#"
    .volta {{
      stroke: #000000;
      stroke-width: {barline};
      stroke-linecap: square;
    }}

    .barline {{
      stroke: #000000;
      stroke-width: {barline};
      stroke-linecap: square;
    }}

    .brace {{
      fill: none;
      stroke: #000000;
      stroke-width: {brace};
      stroke-linecap: round;
      stroke-linejoin: round;
    }}

    .medium-accent {{
      stroke: #000000;
      stroke-width: {accent};
      stroke-linecap: square;
    }}

    .underline {{
      stroke: #000000;
      stroke-linecap: butt;
    }}

    .touch-fill {{
      fill: #000000;
      stroke: none;
    }}

    .dynamic-hairpin {{
      stroke: #000000;
      stroke-width: {span_stroke};
      stroke-linecap: round;
    }}

    .span-dash {{
      stroke: #000000;
      stroke-width: {span_stroke};
      stroke-dasharray: 4 3;
    }}

  </style>
</defs>"#,
        barline = options.system_layout.barline_stroke,
        brace = options.system_layout.brace_stroke,
        accent = options.system_layout.barline_stroke,
        span_stroke = SPAN_STROKE,
    )?;

    Ok(())
}

fn font_rule(
    svg: &mut String,
    selector: &str,
    font: &FontMetrics,
    element: &ElementStyle,
    fallback: &str,
) -> Result<()> {
    let style = if font.italic() { "italic" } else { "normal" };
    let fill = element.color.as_deref().unwrap_or("black");

    writeln!(svg, "    {selector} {{")?;
    writeln!(svg, "      font-family: '{}', {fallback};", font.family())?;
    writeln!(svg, "      font-size: {:.2}px;", font.size())?;
    writeln!(svg, "      font-weight: {};", font.weight())?;

    if let Some(stretch) = stretch_css(font.stretch()) {
        writeln!(svg, "      font-stretch: {stretch};")?;
    }

    writeln!(svg, "      font-style: {style};")?;
    writeln!(svg, "      fill: {fill};")?;
    writeln!(svg, "    }}")?;

    Ok(())
}

fn stretch_css(stretch: FontStretch) -> Option<&'static str> {
    match stretch {
        FontStretch::UltraCondensed => Some("ultra-condensed"),
        FontStretch::ExtraCondensed => Some("extra-condensed"),
        FontStretch::Condensed => Some("condensed"),
        FontStretch::SemiCondensed => Some("semi-condensed"),
        FontStretch::Normal => None,
        FontStretch::SemiExpanded => Some("semi-expanded"),
        FontStretch::Expanded => Some("expanded"),
        FontStretch::ExtraExpanded => Some("extra-expanded"),
        FontStretch::UltraExpanded => Some("ultra-expanded"),
    }
}
