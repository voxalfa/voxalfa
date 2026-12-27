use std::collections::{BTreeMap, HashMap};

use voxalfa_core::{
    ast::lyrics::LyricOperatorKind,
    output::{
        FinalOutput,
        lyrics::{
            LyricEvent, LyricVisitor, LyricsBuilder, LyricsResolver, ResolvedLyrics, TextVisitor,
        },
        metrics::{DummyMeasurer, StringMetric},
    },
};

use crate::{fonts::FontMetrics, model::LyricToken, resolver::pulse::PulseResolverOutput};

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

pub fn build_extra_lyrics(data: &FinalOutput) -> ResolvedLyrics {
    let rows = &data.header.directives.extra_rows;

    let uses_lyrics = rows
        .iter()
        .flat_map(|row| [row.left.as_ref(), row.center.as_ref(), row.right.as_ref()])
        .flatten()
        .flat_map(|cell| &cell.templates)
        .any(|template| template.uses_lyrics());

    if !uses_lyrics {
        return ResolvedLyrics::default();
    }

    let builder = LyricsBuilder::new(DummyMeasurer {});
    let builder_output = builder.build_map::<TextVisitor>(data, 0);
    let resolver = LyricsResolver::new(data.header.lead_voice(), builder_output.lyrics_map);

    resolver.process::<TextVisitor>(data)
}

pub fn fit_pulse_widths(
    width_map: &mut BTreeMap<usize, f32>,
    output: &PulseResolverOutput<'_>,
    extra_padding: f32,
) {
    for block in &output.lyrics {
        for tokens in &block.verses {
            for group in tokens.chunk_by(|a, b| a.start_pulse == b.start_pulse) {
                let Some(pulse) = output.pulses.get(group[0].start_pulse) else {
                    continue;
                };

                let width = group.iter().map(token_width).sum::<f32>() + extra_padding;

                width_map
                    .entry(pulse.time.top.into())
                    .and_modify(|current| *current = current.max(width))
                    .or_insert(width);
            }
        }
    }
}

fn token_width(token: &LyricToken) -> f32 {
    let span = token.end_pulse.saturating_sub(token.start_pulse) as f32;

    token.width / span.max(1.0)
}
