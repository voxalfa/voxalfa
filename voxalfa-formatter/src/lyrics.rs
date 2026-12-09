use std::collections::HashMap;

use voxalfa_core::{
    ast::lyrics::{LyricOperatorKind, LyricSpecialChar},
    output::{
        FinalOutput, PulseMetrics,
        lyrics::{LyricColumnMetrics, LyricEvent, LyricVisitor, LyricsBuilder},
        metrics::StringMetric,
    },
};

struct CharMeasurer {}

impl StringMetric for CharMeasurer {
    type Output = usize;

    fn measure_string(&self, s: &str) -> Self::Output {
        s.chars().count()
    }
}

#[derive(Debug)]
pub struct FormatterLyric {
    pub content: String,
    pub width: usize,
}

pub struct FormatterLyricsOutput {
    pub map: HashMap<usize, FormatterLyric>,
    pub col_width: usize,
}

pub fn build(source: &FinalOutput) -> FormatterLyricsOutput {
    let measurer = CharMeasurer {};
    let builder = LyricsBuilder::new(measurer);
    let PulseMetrics { max_factor, .. } = source.resolve_pulse_metrics();
    let output = builder.build_map::<FormatterVisitor>(source, max_factor);
    let column_width = column_width(&output.columns, max_factor);

    let widths = output
        .columns
        .iter()
        .map(|col| (col.sid, col.lyric_width))
        .collect::<HashMap<_, _>>();

    let lyrics = output
        .lyrics_map
        .into_iter()
        .map(|(sid, content)| {
            let width = widths[&sid];
            (sid, FormatterLyric { content, width })
        })
        .collect();

    FormatterLyricsOutput {
        map: lyrics,
        col_width: column_width,
    }
}

fn normalized_width(column: &LyricColumnMetrics<usize>) -> usize {
    (column.lyric_width as f32 / column.ratio).ceil() as usize
}

fn column_width(columns: &[LyricColumnMetrics<usize>], max_factor: u8) -> usize {
    let width = columns
        .iter()
        .map(normalized_width)
        .max()
        .unwrap_or_default();

    let exact = columns
        .iter()
        .any(|col| normalized_width(col) == width && col.span == 1 && col.factor == max_factor);

    width + usize::from(exact)
}

#[derive(Default)]
struct FormatterVisitor {
    buffer: String,
}

impl FormatterVisitor {
    fn push_special_char(&mut self, ch: LyricSpecialChar) {
        let value = match ch {
            LyricSpecialChar::Backslash => "&bls",
            LyricSpecialChar::Tilde => "&tld",
            LyricSpecialChar::Backtick => "&btk",
            LyricSpecialChar::LeftChrevron => "&lch",
            LyricSpecialChar::RightChevron => "&rch",
            LyricSpecialChar::Slash => "&sls",
            LyricSpecialChar::LeftParen => "&lpr",
            LyricSpecialChar::RightParen => "&rpr",
            LyricSpecialChar::At => "&atr",
            LyricSpecialChar::Ampersand => "&amp",
            LyricSpecialChar::Semicolumn => "&scl",
            LyricSpecialChar::Dot => "&dot",
        };

        self.buffer.push_str(value);
    }
}

impl LyricVisitor for FormatterVisitor {
    type Output = String;

    fn get_operator(operator: LyricOperatorKind) -> Option<char> {
        match operator {
            LyricOperatorKind::Space => Some(' '),
            LyricOperatorKind::Concat => Some('_'),
            LyricOperatorKind::Newline => Some('\\'),
        }
    }

    fn handle_event(&mut self, event: LyricEvent) {
        match event {
            LyricEvent::UnderlineStart | LyricEvent::UnderlineEnd => self.buffer.push('`'),
            LyricEvent::GroupStart => self.buffer.push('('),
            LyricEvent::GroupEnd => self.buffer.push(')'),
            LyricEvent::Placeholder => self.buffer.push('~'),
            LyricEvent::Text(text) => self.buffer.push_str(text),
            LyricEvent::SpecialChar(ch) => self.push_special_char(ch),
            LyricEvent::Span(span) if span > 1 => self.buffer.push_str(&format!("@{span}")),
            LyricEvent::Operator(op) if let Some(ch) = Self::get_operator(op) => {
                self.buffer.push(ch)
            }
            _ => {}
        }
    }

    fn into_output(self) -> Self::Output {
        self.buffer
    }
}
