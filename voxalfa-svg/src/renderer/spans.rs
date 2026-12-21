use std::collections::HashMap;

use voxalfa_core::ast::directives::BoxAssignment;

use crate::{model::SpanKind, renderer::context::LayoutContext};

use super::{
    collision::Rect,
    constants::*,
    dynamics::voice_row,
    geometry::SystemGeometry,
    markers::{MarkerLayout, PlacedMarker},
    systems::SystemRow,
};

#[derive(Debug)]
pub struct SpanPlan {
    row_height: f32,
    local_counts: HashMap<usize, usize>,
}

impl SpanPlan {
    pub fn new(ctx: &LayoutContext, markers: &MarkerLayout) -> Self {
        let row_height = ctx.span_row_height();
        let mut local_counts = HashMap::new();

        for span in &ctx.system.spans {
            let Some(voice) = span.voice else {
                continue;
            };

            if markers.find_dynamics(voice.id).is_none() {
                *local_counts.entry(voice.id).or_default() += 1;
            }
        }

        Self {
            row_height,
            local_counts,
        }
    }

    pub fn row_height(&self) -> f32 {
        self.row_height
    }

    pub fn local_height(&self, voice_id: usize) -> f32 {
        self.local_counts
            .get(&voice_id)
            .copied()
            .unwrap_or_default() as f32
            * self.row_height
    }

    pub fn layout(
        &self,
        ctx: &LayoutContext,
        layout: &MarkerLayout,
        rows: &[SystemRow],
    ) -> Vec<PlacedSpan> {
        if ctx.system.spans.is_empty() {
            return Vec::new();
        }

        let style = &ctx.options.elements.dynamic;
        let geometry = SystemGeometry::new(*ctx);
        let markers = &layout.markers;
        let row_height = self.row_height();
        let label_gap = ctx.fonts.label.dynamic.size() * SPAN_LABEL_GAP;

        let mut spans = Vec::new();
        let mut local_lanes = HashMap::<usize, usize>::new();

        for span in &ctx.system.spans {
            let label_font = if span.kind.is_tempo() {
                &ctx.fonts.label.tempo
            } else {
                &ctx.fonts.label.dynamic
            };

            let center_y = if let Some(voice) = span.voice {
                let Some(row) = voice_row(rows, voice.id) else {
                    continue;
                };

                if let Some(marker) = layout.find_dynamics(voice.id) {
                    ctx.fonts.label.dynamic.line_center(marker.y)
                } else {
                    let lane = local_lanes.entry(voice.id).or_default();
                    let top = row.y - self.local_height(voice.id);
                    let center_y = top + row_height * (*lane as f32 + 0.5);

                    *lane += 1;
                    center_y
                }
            } else {
                let marker = layout
                    .find_endpoint(span, false)
                    .or_else(|| layout.find_endpoint(span, true));

                if let Some(marker) = marker {
                    ctx.fonts.label.dynamic.line_center(marker.y)
                } else {
                    label_font.line_center(layout.baseline())
                }
            };

            let baseline = center_y + (label_font.ascent() - label_font.descent()) / 2.0;
            let fallback_start_x = geometry.note_x(span.start, span.start_unit) + style.left();
            let fallback_end_x = geometry.note_x(span.end, span.end_unit) - style.right();

            let start_x = geometry
                .note_bounds(span.start, span.start_unit, span.voice)
                .map(|(start, _)| start + style.left())
                .unwrap_or(fallback_start_x);

            let end_x = geometry
                .note_bounds(span.end, span.end_unit, span.voice)
                .map(|(_, end)| end - style.right())
                .unwrap_or(fallback_end_x);

            let start_x = match layout.find_endpoint(span, false) {
                Some(marker) => {
                    let (_, right) = marker.horizontal_bounds();
                    (right + label_gap).max(start_x)
                }
                None => start_x,
            };

            let end_x = match layout.find_endpoint(span, true) {
                Some(marker) => {
                    let (left, _) = marker.horizontal_bounds();
                    (left - label_gap).min(end_x)
                }
                None => end_x,
            };

            let label = if span.kind.is_tempo() || (!span.fits && !span.continued) {
                Some(format!("{}.", span.kind.label()))
            } else {
                None
            };

            let label_width = label
                .as_ref()
                .map(|label| label_font.width(label))
                .unwrap_or_default();

            spans.push(PlacedSpan {
                kind: span.kind,
                start_x,
                end_x: end_x.max(start_x + 1.0),
                center_y,
                baseline,
                label_width,
                label,
                continuation: !span.fits && span.continued,
            });
        }

        self.resolve_collisions(&mut spans, markers, ctx);

        spans
    }

    fn resolve_collisions(
        &self,
        spans: &mut [PlacedSpan],
        markers: &[PlacedMarker],
        ctx: &LayoutContext,
    ) {
        let half_height = self.row_height / 2.0;
        let gap = ctx.fonts.label.dynamic.size() * SPAN_VOICE_GAP;

        let marker_obstacles = markers
            .iter()
            .map(|marker| (marker, marker.rect(ctx.fonts)))
            .collect::<Vec<_>>();
        let mut span_obstacles = Vec::new();

        for (index, placed) in spans.iter_mut().enumerate() {
            let endpoint = &ctx.system.spans[index];

            loop {
                let mut rect = placed.rect(half_height);

                let marker_hit = marker_obstacles.iter().find(|(marker, obstacle)| {
                    marker.pulse != endpoint.start
                        && marker.pulse != endpoint.end
                        && rect.intersects_with_gap(obstacle, gap)
                });

                let span_hit = span_obstacles
                    .iter()
                    .find(|obstacle| rect.intersects_with_gap(obstacle, gap));

                let Some(obstacle) = marker_hit.map(|(_, rect)| rect).or(span_hit) else {
                    break;
                };

                let shift = rect.shift_above(obstacle, gap);

                placed.center_y -= shift;
                placed.baseline -= shift;
            }

            span_obstacles.push(placed.rect(half_height));
        }
    }
}

impl PlacedSpan {
    fn rect(&self, half_height: f32) -> Rect {
        Rect {
            left: self.start_x.min(self.end_x),
            right: self.start_x.max(self.end_x),
            top: self.center_y - half_height,
            bottom: self.center_y + half_height,
        }
    }
}

#[derive(Debug)]
pub struct PlacedSpan {
    pub kind: SpanKind,
    pub start_x: f32,
    pub end_x: f32,
    pub center_y: f32,
    pub baseline: f32,
    pub label: Option<String>,
    pub label_width: f32,
    pub continuation: bool,
}
