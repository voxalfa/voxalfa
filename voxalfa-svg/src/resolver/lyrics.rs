use std::collections::HashMap;

use voxalfa_core::{
    ast::lyrics::LyricOperatorKind,
    output::{
        FinalOutput,
        lyrics::{LyricEvent, LyricVisitor, LyricsBuilder},
        metrics::StringMetric,
    },
};

use crate::fonts::FontMetrics;

#[derive(Default)]
struct SvgVisitorOutput {
    content: String,
    underlines: Vec<usize>,
}

impl AsRef<str> for SvgVisitorOutput {
    fn as_ref(&self) -> &str {
        &self.content
    }
}

#[derive(Default)]
struct SvgVisitor {
    buffer: String,
    underlines: Vec<usize>,
}

impl LyricVisitor for SvgVisitor {
    type Output = SvgVisitorOutput;

    fn get_operator(operator: LyricOperatorKind) -> Option<char> {
        match operator {
            LyricOperatorKind::Concat => None,
            LyricOperatorKind::Space | LyricOperatorKind::Newline => Some(' '),
        }
    }

    fn handle_event(&mut self, event: LyricEvent) {
        match event {
            LyricEvent::UnderlineStart | LyricEvent::UnderlineEnd => {
                self.underlines.push(self.buffer.len())
            }
            LyricEvent::Text(text) => self.buffer.push_str(text),
            LyricEvent::SpecialChar(ch) => self.buffer.push_str(&ch.to_string()),
            LyricEvent::Operator(operator) => {
                if let Some(ch) = Self::get_operator(operator) {
                    self.buffer.push(ch);
                }
            }
            _ => {}
        }
    }

    fn into_output(self) -> Self::Output {
        SvgVisitorOutput {
            content: self.buffer,
            underlines: self.underlines,
        }
    }
}

#[derive(Debug, Default)]
pub struct SvgLyric {
    pub content: String,
    pub width: f32,
    pub underlines: Vec<f32>,
}

impl SvgLyric {
    fn new(output: SvgVisitorOutput, fonts: &FontMetrics) -> Self {
        let underlines = output
            .underlines
            .iter()
            .map(|&index| fonts.measure_string(&output.content[..index]))
            .collect();

        Self {
            width: fonts.measure_string(&output.content),
            content: output.content,
            underlines,
        }
    }
}

#[derive(Debug)]
pub struct SvgLyricsOutput {
    pub lyrics_map: HashMap<usize, SvgLyric>,
}

pub fn build(fonts: &FontMetrics, data: &FinalOutput, max_factor: u8) -> SvgLyricsOutput {
    let builder = LyricsBuilder::new(fonts);
    let output = builder.build_map::<SvgVisitor>(data, max_factor);

    let lyrics_map = output
        .lyrics_map
        .into_iter()
        .map(|(sid, value)| (sid, SvgLyric::new(value, fonts)))
        .collect::<HashMap<_, _>>();

    SvgLyricsOutput { lyrics_map }
}
