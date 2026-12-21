use voxalfa_core::ast::directives::BoxAssignment;

use crate::{fonts::FontMetrics, renderer::context::LayoutContext};

use super::{collision::Rect, constants::*, markers::MarkerLayout, spans::PlacedSpan};

impl MarkerLayout {
    pub fn layout_voltas(&mut self, ctx: &LayoutContext) -> Vec<PlacedVolta> {
        let style = &ctx.options.elements.volta;
        let pulse_offsets = &ctx.system.pulse_offsets;

        let mut voltas = Vec::new();

        for (index, volta) in ctx.system.voltas.iter().enumerate() {
            if volta.start >= volta.end {
                continue;
            }

            let start_x = pulse_offsets[volta.start];
            let mut end_x =
                pulse_offsets[volta.end - 1] + ctx.system.pulses[volta.end - 1].pulse_width;

            let has_adjacent_volta = ctx
                .system
                .voltas
                .get(index + 1)
                .is_some_and(|next| next.start == volta.end);

            if has_adjacent_volta {
                end_x -= ctx.fonts.text.note.size() * DOUBLE_BARLINE_GAP;
            }

            let text = if volta.open_start {
                String::new()
            } else {
                format!("{}.", volta.number)
            };

            let text_width = ctx.fonts.label.volta.width(&text);
            let padding = ctx.fonts.label.volta.size() * VOLTA_TEXT_INSET;

            let text_x = (start_x + style.left() + padding)
                .min((end_x - padding - text_width).max(start_x + padding));

            voltas.push(PlacedVolta {
                start_x,
                end_x,
                label: text,
                label_x: text_x,
                label_width: text_width,
                label_baseline: 0.0,
                line_y: 0.0,
                open_start: volta.open_start,
                open_end: volta.open_end,
            });
        }

        self.pad_markers(&voltas, ctx.fonts.label.volta.size() * VOLTA_TEXT_INSET);

        voltas
    }

    pub fn place_voltas(
        &self,
        ctx: &LayoutContext,
        spans: &[PlacedSpan],
        voltas: &mut [PlacedVolta],
    ) {
        if voltas.is_empty() {
            return;
        }

        let font = &ctx.fonts.label.volta;
        let gap = ctx.options.system_layout.marker_gap;
        let bracket_half = font.size() * VOLTA_BRACKET_HALF;
        let half_height = ctx.span_row_height() / 2.0;

        let mut obstacles = self
            .markers
            .iter()
            .map(|marker| marker.rect(ctx.fonts))
            .collect::<Vec<_>>();

        obstacles.extend(spans.iter().map(|span| Rect {
            left: span.start_x.min(span.end_x),
            right: span.start_x.max(span.end_x),
            top: span.center_y - half_height,
            bottom: span.center_y + half_height,
        }));

        for volta in voltas {
            let mut baseline = self.baseline();

            loop {
                let (label_rect, bracket_rect) = volta.rects(baseline, font, gap, bracket_half);
                let mut shift: f32 = 0.0;

                for obstacle in &obstacles {
                    if label_rect.intersects(obstacle) {
                        shift = shift.max(label_rect.bottom - obstacle.top + gap);
                    }

                    if bracket_rect.intersects(obstacle) {
                        shift = shift.max(bracket_rect.bottom - obstacle.top + gap);
                    }
                }

                if shift <= 0.0 {
                    break;
                }

                baseline -= shift;
            }

            let (label_rect, bracket_rect) = volta.rects(baseline, font, gap, bracket_half);

            obstacles.extend([label_rect, bracket_rect]);
            volta.label_baseline = baseline;
            volta.line_y = bar_baseline(baseline, font, gap);
        }
    }

    fn pad_markers(&mut self, voltas: &[PlacedVolta], padding: f32) {
        for volta in voltas {
            let padded_end = volta.end_x - padding;

            for marker in &mut self.markers {
                let (left, right) = marker.horizontal_bounds();

                if left < volta.end_x && right > padded_end {
                    marker.x -= right - padded_end;
                }
            }
        }
    }
}

fn bar_baseline(label_y: f32, font: &FontMetrics, gap: f32) -> f32 {
    label_y - font.ascent() - gap
}

impl PlacedVolta {
    pub fn rects(
        &self,
        baseline: f32,
        font: &FontMetrics,
        gap: f32,
        bracket_half: f32,
    ) -> (Rect, Rect) {
        let label = Rect {
            left: self.label_x,
            right: self.label_x + self.label_width,
            top: baseline - font.ascent(),
            bottom: baseline + font.descent(),
        };

        let line_y = bar_baseline(baseline, font, gap);

        let bracket = Rect {
            left: self.start_x,
            right: self.end_x,
            top: line_y - bracket_half,
            bottom: line_y + bracket_half,
        };

        (label, bracket)
    }
}

#[derive(Debug)]
pub struct PlacedVolta {
    pub start_x: f32,
    pub end_x: f32,
    pub label: String,
    pub label_x: f32,
    pub label_width: f32,
    pub label_baseline: f32,
    pub line_y: f32,
    pub open_start: bool,
    pub open_end: bool,
}
