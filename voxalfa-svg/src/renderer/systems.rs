use voxalfa_core::ast::directives::BoxAssignment;

use crate::{
    fonts::Fonts,
    model::{System, VoiceInstance},
    renderer::markers::PlacedMarker,
};

use super::{
    constants::*,
    context::LayoutContext,
    dynamics::{has_voice_dynamic, place_voice_dynamics},
    geometry::SystemGeometry,
    lyrics::{self, PlacedLyric},
    markers::{MarkerLayout, layout_markers},
    spans::{PlacedSpan, SpanPlan, layout_spans},
    voltas::{PlacedVolta, layout_voltas, place_voltas},
};

pub fn layout_system(ctx: &LayoutContext) -> SystemLayout {
    let mut marker_layout = layout_markers(ctx);
    let mut voltas = layout_voltas(ctx, &mut marker_layout);

    let geometry = SystemGeometry::new(*ctx);
    let lyric_rows = collect_lyric_rows(ctx.system);
    let span_plan = SpanPlan::new(ctx, &marker_layout);
    let baseline = marker_layout.reserve_height(ctx, &voltas);

    let (rows, column) = layout_rows(ctx, &marker_layout, &lyric_rows, &span_plan, &geometry);

    place_voice_dynamics(ctx, &mut marker_layout, &rows);

    let spans = layout_spans(ctx, &marker_layout, &rows, &span_plan, baseline);
    let span_half_height = span_plan.row_height() / 2.0;

    place_voltas(ctx, &marker_layout, &spans, span_half_height, &mut voltas);

    let offset = marker_layout.top_offset(ctx, &spans, &voltas, span_half_height);
    let height = column.height + marker_layout.height + offset;

    SystemLayout {
        rows,
        markers: marker_layout.markers,
        spans,
        voltas,
        offset,
        height,
    }
}

pub fn solfa_segments(rows: &[SystemRow], fonts: &Fonts, y: f32) -> Vec<(f32, f32)> {
    let note = &fonts.text.note;
    let mut segments = Vec::new();
    let mut current: Option<(f32, f32)> = None;

    for row in rows {
        match &row.kind {
            SystemRowKind::Voice(_) => {
                let baseline = note.centered_baseline(y + row.y, row.height);
                let top = baseline - note.ascent();
                let bottom = baseline + note.descent();

                current = match current {
                    Some((start, _)) => Some((start, bottom)),
                    None => Some((top, bottom)),
                };
            }
            SystemRowKind::Lyric { .. } => {
                if let Some(segment) = current.take() {
                    segments.push(segment);
                }
            }
        }
    }

    if let Some(segment) = current {
        segments.push(segment);
    }

    segments
}

fn collect_lyric_rows(system: &System) -> Vec<Vec<(usize, usize)>> {
    let mut rows = vec![Vec::new(); system.voices.len()];

    for (group_index, group) in system.lyric_groups.iter().enumerate() {
        let last_voice = group
            .voices
            .iter()
            .filter_map(|voice| system.voices.iter().position(|item| item == voice))
            .max();

        if let Some(last_voice) = last_voice {
            for (verse_index, verse) in group.verses.iter().enumerate() {
                if !verse.is_empty() {
                    rows[last_voice].push((group_index, verse_index));
                }
            }
        };
    }

    rows
}

fn layout_rows(
    ctx: &LayoutContext,
    marker_layout: &MarkerLayout,
    lyric_rows: &[Vec<(usize, usize)>],
    span_plan: &SpanPlan,
    geometry: &SystemGeometry,
) -> (Vec<SystemRow>, ColumnLayout) {
    let elements = &ctx.options.elements;

    let voice_height = ctx.fonts.text.note.line_height() + elements.note.y_space();

    let lyric_height = ctx.fonts.text.lyric.line_height() + elements.lyrics.y_space();

    let dynamic_height = ctx.fonts.label.dynamic.line_height()
        + elements.dynamic.y_space()
        + ctx.fonts.label.dynamic.size() * SPAN_VOICE_GAP;

    let global_voice = ctx.system.voices.first().map(|voice| voice.id);

    let mut specs = Vec::new();
    let mut kinds = Vec::new();

    for (voice_index, voice) in ctx.system.voices.iter().enumerate() {
        let has_dynamic = has_voice_dynamic(&marker_layout.markers, *voice, global_voice);

        specs.push(RowSpec {
            height: voice_height,
            gap_before: if has_dynamic { dynamic_height } else { 0.0 }
                + span_plan.local_height(voice.id),
        });

        kinds.push(SystemRowKind::Voice(*voice));

        for &(group_index, verse_index) in &lyric_rows[voice_index] {
            specs.push(RowSpec {
                height: lyric_height,
                gap_before: 0.0,
            });

            let tokens = &ctx.system.lyric_groups[group_index].verses[verse_index];
            let segments = lyrics::place_lyrics(ctx, tokens, geometry);

            kinds.push(SystemRowKind::Lyric { segments });
        }
    }

    let column = layout_column(&specs);

    let rows = kinds
        .into_iter()
        .enumerate()
        .map(|(index, kind)| SystemRow {
            y: column.row_offsets[index] + marker_layout.height,
            height: specs[index].height,
            kind,
        })
        .collect();

    (rows, column)
}

fn layout_column(specs: &[RowSpec]) -> ColumnLayout {
    let mut row_offsets = Vec::with_capacity(specs.len());
    let mut y = 0.0;

    for spec in specs {
        y += spec.gap_before;
        row_offsets.push(y);
        y += spec.height;
    }

    ColumnLayout {
        row_offsets,
        height: y,
    }
}

#[derive(Debug)]
struct RowSpec {
    height: f32,
    gap_before: f32,
}

#[derive(Debug)]
pub struct SystemLayout {
    pub rows: Vec<SystemRow>,
    pub markers: Vec<PlacedMarker>,
    pub spans: Vec<PlacedSpan>,
    pub voltas: Vec<PlacedVolta>,
    pub offset: f32,
    pub height: f32,
}

#[derive(Debug)]
pub struct SystemRow {
    pub y: f32,
    pub height: f32,
    pub kind: SystemRowKind,
}

#[derive(Debug)]
pub enum SystemRowKind {
    Voice(VoiceInstance),
    Lyric { segments: Vec<PlacedLyric> },
}

#[derive(Debug)]
pub struct ColumnLayout {
    pub row_offsets: Vec<f32>,
    pub height: f32,
}
