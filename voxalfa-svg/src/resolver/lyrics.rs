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
            LyricOperatorKind::Concat => Some('-'),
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
            LyricEvent::Operator(op) => {
                if let Some(ch) = Self::get_operator(op) {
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
    pub right_align: bool,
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
            content: output.content,
            underlines,
            ..Default::default()
        }
    }
}

#[derive(Debug)]
pub struct SvgLyricsOutput {
    pub lyrics_map: HashMap<usize, SvgLyric>,
    pub pulse_width: f32,
}

#[derive(Clone, Copy)]
struct LyricState {
    sid: usize,
    ratio: f32,
    width: f32,
    plain_width: f32,
    concat: bool,
}

const CONCAT_TOLERANCE_RATIO: f32 = 0.2;

pub fn build(
    fonts: &FontMetrics,
    data: &FinalOutput,
    max_factor: u8,
    base_pulse_width: f32,
) -> SvgLyricsOutput {
    let builder = LyricsBuilder::new(fonts);
    let output = builder.build_map::<SvgVisitor>(data, max_factor);

    let mut lyrics_map = output
        .lyrics_map
        .into_iter()
        .map(|(sid, value)| (sid, SvgLyric::new(value, fonts)))
        .collect::<HashMap<_, _>>();

    let mut pulse_width: f32 = 0.0;
    let mut pending = Vec::new();
    let mut prev: Option<LyricState> = None;

    for column in &output.columns {
        if column.pulse_start {
            prev = None;
        }

        let lyric = lyrics_map.get_mut(&column.sid).unwrap();

        let concat = column.operator == Some(LyricOperatorKind::Concat)
            && lyric
                .content
                .chars()
                .last()
                .is_some_and(char::is_alphabetic);

        if concat {
            lyric.content.push('-');
        }

        let width = column.lyric_width + column.operator_width;
        let plain_width = column.lyric_width;
        let norm_width = width / column.ratio;

        lyric.width = width;

        if column.col_id == 0 || column.span > 1 {
            pulse_width = pulse_width.max(norm_width);
        } else {
            let mut required = prev
                .map(|p| (width + p.width) / (p.ratio + column.ratio))
                .unwrap_or_default()
                .min(norm_width);

            if required >= pulse_width
                && let Some(prev) = prev
                && prev.concat
            {
                let without_concat = (width + prev.plain_width) / (prev.ratio + column.ratio);
                let tolerance = column.operator_width * CONCAT_TOLERANCE_RATIO;

                if prev.width - pulse_width < column.operator_width + tolerance {
                    let prev_lyric = lyrics_map.get_mut(&prev.sid).unwrap();
                    prev_lyric.content.pop();
                    prev_lyric.width = prev.plain_width;
                    required = without_concat;
                }
            }

            pulse_width = pulse_width.max(required);
            pending.push((norm_width, column.sid));
        }

        prev = Some(LyricState {
            sid: column.sid,
            ratio: column.ratio,
            width,
            plain_width,
            concat,
        });
    }

    for (width, sid) in pending {
        if width > pulse_width {
            lyrics_map.get_mut(&sid).unwrap().right_align = true;
        }
    }

    SvgLyricsOutput {
        lyrics_map,
        pulse_width,
    }
}
