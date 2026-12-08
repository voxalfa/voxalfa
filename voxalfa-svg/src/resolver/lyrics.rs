use voxalfa_core::{
    ast::lyrics::LyricOperatorKind,
    output::{
        FinalOutput,
        lyrics::{LyricsBuilder, LyricsBuilderOutput},
    },
};

use crate::{fonts::FontMetrics, visitor::SvgVisitor};

#[derive(Clone, Copy)]
struct LyricState {
    sid: usize,
    ratio: f32,
    width: f32,
    plain_width: f32,
    has_concat: bool,
}

pub fn build_map(
    fonts: &FontMetrics,
    data: &FinalOutput,
    max_factor: u8,
) -> (LyricsBuilderOutput<f32>, f32) {
    let builder = LyricsBuilder::new(fonts);
    let mut output = builder.build_map::<SvgVisitor>(data, max_factor);
    let mut ref_width: f32 = 0.0;
    let mut pending = Vec::new();
    let mut prev: Option<LyricState> = None;

    for column in &output.columns {
        if column.pulse_start {
            prev = None;
        }

        let Some(lyric) = output.lyrics_map.get_mut(&column.sid) else {
            continue;
        };

        let concat = column.operator == Some(LyricOperatorKind::Concat)
            && lyric
                .content
                .chars()
                .last()
                .is_some_and(char::is_alphabetic);

        if concat {
            lyric.content.push('-');
        }

        let width = lyric.layout_width;
        let plain_width = lyric.width;
        let norm_width = width / column.ratio;

        if column.col_id == 0 || column.span > 1 {
            ref_width = ref_width.max(norm_width);
        } else {
            let mut required = prev
                .map(|p| (width + p.width) / (p.ratio + column.ratio))
                .unwrap_or_default()
                .min(norm_width);

            if required >= ref_width
                && let Some(prev) = prev
                && prev.has_concat
            {
                let without_concat = (width + prev.plain_width) / (prev.ratio + column.ratio);

                if without_concat < required {
                    required = without_concat;

                    if let Some(lyric) = output.lyrics_map.get_mut(&prev.sid) {
                        lyric.content.pop();
                        lyric.layout_width = lyric.width;
                    }
                }
            }

            ref_width = ref_width.max(required);
            pending.push((norm_width, column.sid));
        }

        prev = Some(LyricState {
            sid: column.sid,
            ratio: column.ratio,
            width,
            plain_width,
            has_concat: concat,
        });
    }

    for (width, sid) in pending {
        if width > ref_width
            && let Some(lyric) = output.lyrics_map.get_mut(&sid)
        {
            lyric.right_align = true;
        }
    }

    (output, ref_width)
}
