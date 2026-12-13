use voxalfa_core::ast::{lyrics::LyricOperatorKind, solfa::PulseAccent};

use crate::{
    model::LyricToken,
    renderer::{context::LayoutContext, geometry::SystemGeometry},
};

#[derive(Debug)]
pub struct PlacedLyric {
    pub x: f32,
    pub text: String,
    pub underlines: Vec<f32>,
}

#[derive(Debug)]
struct Segment {
    x: f32,
    width: f32,
    text: String,
    underlines: Vec<f32>,
    start: usize,
}

pub fn place_lyrics(
    ctx: &LayoutContext,
    tokens: &[LyricToken],
    geometry: &SystemGeometry,
) -> Vec<PlacedLyric> {
    let font = &ctx.fonts.text.lyric;
    let base = ctx.options.elements.lyrics.left();
    let hyphen = font.width("-");
    let space = font.width(" ");

    let tokens = tokens
        .iter()
        .filter(|token| !token.text.is_empty())
        .collect::<Vec<_>>();

    let starts = tokens
        .iter()
        .map(|token| {
            token.start_unit == 0.0
                && ctx
                    .system
                    .pulses
                    .get(token.start_pulse)
                    .is_some_and(|pulse| pulse.accent == PulseAccent::Strong)
        })
        .collect::<Vec<_>>();

    let positions = tokens
        .iter()
        .enumerate()
        .map(|(index, token)| {
            let lead = if starts[index] {
                ctx.note_metrics.barline_inset()
            } else {
                ctx.note_metrics.lead
            };

            base + ctx.system.pulse_offsets[token.start_pulse]
                + token.start_unit * geometry.usable_width(token.start_pulse)
                + lead
        })
        .collect::<Vec<_>>();

    let ends = tokens
        .iter()
        .map(|token| {
            base + ctx.system.pulse_offsets[token.end_pulse]
                + token.end_unit * geometry.usable_width(token.end_pulse)
        })
        .collect::<Vec<_>>();

    let mut segments: Vec<Segment> = Vec::new();
    let mut prev_token: Option<&LyricToken> = None;
    let mut last_end = f32::NEG_INFINITY;

    for (index, token) in tokens.iter().enumerate() {
        let mut x = positions[index];

        let mut end = ends[index];

        if token.end_unit == 0.0 || token.end_unit == 1.0 {
            let next = token.end_pulse + 1;

            if let Some(pulse) = ctx.system.pulses.get(next) {
                end = ctx.system.pulse_offsets[next] + pulse.pulse_width;
            }
        }

        if !starts[index] && x + token.width > end {
            x = end - token.width;
        }

        if let Some(prev) = prev_token {
            let concat = prev.operator == Some(LyricOperatorKind::Concat);

            if concat {
                let same_measure = is_same_measure(ctx, prev, token);
                let room = x - last_end;

                if same_measure
                    && room < hyphen
                    && let Some(segment) = segments.last_mut()
                {
                    let prefix = segment.width;
                    let underlines = token.underlines.iter().map(|offset| prefix + offset);

                    segment.underlines.extend(underlines);
                    segment.text.push_str(&token.text);
                    segment.width += token.width;

                    last_end = fit_last(&mut segments, ctx, base, &tokens);
                    prev_token = Some(token);

                    continue;
                }

                let is_alphabetic = prev.text.chars().last().is_some_and(char::is_alphabetic);

                if is_alphabetic && let Some(segment) = segments.last_mut() {
                    segment.text.push('-');
                    segment.width += hyphen;

                    last_end = fit_last(&mut segments, ctx, base, &tokens);
                }
            } else if is_same_measure(ctx, prev, token) {
                x = x.max(last_end + space);
            }
        }

        x = x.max(last_end);

        segments.push(Segment {
            x,
            width: token.width,
            text: token.text.clone(),
            underlines: token.underlines.clone(),
            start: index,
        });

        last_end = fit_last(&mut segments, ctx, base, &tokens);
        prev_token = Some(token);
    }

    if let Some(last) = tokens.last() {
        let continues = last.operator == Some(LyricOperatorKind::Concat);

        if continues {
            let letter = last.text.chars().last().is_some_and(char::is_alphabetic);

            if letter && let Some(segment) = segments.last_mut() {
                segment.text.push('-');
                segment.width += hyphen;
            }
        }
    }

    fit_last(&mut segments, ctx, base, &tokens);

    segments
        .into_iter()
        .map(|segment| PlacedLyric {
            x: segment.x,
            text: segment.text,
            underlines: segment.underlines,
        })
        .collect()
}

fn fit_last(
    segments: &mut [Segment],
    ctx: &LayoutContext,
    base: f32,
    tokens: &[&LyricToken],
) -> f32 {
    let Some((segment, rest)) = segments.split_last_mut() else {
        return f32::NEG_INFINITY;
    };

    let boundary = measure_end(ctx, base, tokens[segment.start].start_pulse);

    let left = rest
        .last()
        .map_or(f32::NEG_INFINITY, |item| item.x + item.width);

    let overflow = segment.x + segment.width - boundary;

    if overflow > 0.0 {
        segment.x = (segment.x - overflow).max(left);
    }

    segment.x + segment.width
}

fn measure_end(ctx: &LayoutContext, base: f32, pulse: usize) -> f32 {
    let pulses = &ctx.system.pulses;
    let mut end = pulses.len();

    for (index, item) in pulses.iter().enumerate().skip(pulse + 1) {
        if item.measure_start {
            end = index;
            break;
        }
    }

    let x = match pulses.get(end) {
        Some(_) => ctx.system.pulse_offsets[end],
        None => {
            let last = pulses.len() - 1;
            ctx.system.pulse_offsets[last] + pulses[last].pulse_width
        }
    };

    base + x
}

fn is_same_measure(ctx: &LayoutContext, current: &LyricToken, next: &LyricToken) -> bool {
    let start = current.start_pulse + 1;
    let end = next.start_pulse;

    if start > end || end >= ctx.system.pulses.len() {
        return true;
    }

    !ctx.system.pulses[start..=end]
        .iter()
        .any(|pulse| pulse.measure_start)
}
