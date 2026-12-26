use voxalfa_core::ast::directives::{BoxAssignment, ElementStyle, LabelAlign};

use crate::{
    fonts::{FontMetrics, Fonts},
    model::{
        MarkerGlyph, MarkerKind, SystemMarker, SystemSpan, TextAnchor, TextUnderline, VoiceInstance,
    },
    options::RenderOptions,
    renderer::context::LayoutContext,
};

use super::{
    collision::Rect,
    constants::{SUPERSCRIPT_GAP, VOLTA_BRACKET_HALF},
    geometry::{FLOAT_ERROR, SystemGeometry, segno_height, segno_width, touch_width},
    spans::PlacedSpan,
    voltas::PlacedVolta,
};

pub fn layout_markers(ctx: &LayoutContext) -> MarkerLayout {
    let global_voice = ctx.system.voices.first().map(|voice| voice.id);

    let (voice_dynamics, stacked): (Vec<_>, Vec<_>) =
        ctx.system.markers.iter().partition(|marker| {
            marker.kind == MarkerKind::Dynamic
                && marker
                    .voice
                    .as_ref()
                    .is_some_and(|voice| Some(voice.id) != global_voice)
        });

    let geometry = SystemGeometry::new(*ctx);

    let markers = stacked
        .into_iter()
        .map(|marker| place_marker(ctx, &geometry, marker))
        .collect::<Vec<_>>();

    let mut layout = stack_markers(ctx, markers);

    layout.markers.extend(
        voice_dynamics
            .into_iter()
            .map(|marker| place_marker(ctx, &geometry, marker)),
    );

    layout
}

fn marker_font<'a>(kind: &MarkerKind, fonts: &'a Fonts) -> &'a FontMetrics {
    match kind {
        MarkerKind::Jump => &fonts.label.jump,
        MarkerKind::TimeSignature => &fonts.label.time,
        MarkerKind::Touch => &fonts.label.mark,
        MarkerKind::Mark => &fonts.label.mark,
        MarkerKind::Dynamic => &fonts.label.dynamic,
        MarkerKind::Bpm => &fonts.label.bpm,
        MarkerKind::Key { style } => style
            .as_ref()
            .and_then(|s| fonts.custom.get(s.as_str()))
            .unwrap_or(&fonts.label.key),
        MarkerKind::Label { style, .. } => style
            .as_ref()
            .and_then(|s| fonts.custom.get(s.as_str()))
            .unwrap_or(&fonts.label.mark),
        MarkerKind::Tempo { style } => style
            .as_ref()
            .and_then(|s| fonts.custom.get(s.as_str()))
            .unwrap_or(&fonts.label.tempo),
    }
}

fn spread_markers(markers: &mut [PlacedMarker], gap: f32) {
    markers.sort_by(|lhs, rhs| lhs.x.total_cmp(&rhs.x));

    let mut right_edge = f32::NEG_INFINITY;

    for marker in markers {
        let (left, _) = marker.horizontal_bounds();
        let shift = (right_edge + gap - left).max(0.0);

        marker.x += shift;
        right_edge = left + marker.width + shift;
    }
}

fn marker_style<'a>(kind: &MarkerKind, options: &'a RenderOptions) -> Option<&'a ElementStyle> {
    match kind {
        MarkerKind::Key { style: Some(style) } => options.elements.custom.get(style.as_str()),
        MarkerKind::Key { .. } => Some(&options.elements.key_label),
        MarkerKind::Label {
            style: Some(style), ..
        } => options.elements.custom.get(style.as_str()),
        MarkerKind::Label { .. } => Some(&options.elements.mark),
        MarkerKind::Jump => Some(&options.elements.jump),
        MarkerKind::Mark => Some(&options.elements.mark),
        MarkerKind::Dynamic => Some(&options.elements.dynamic),
        MarkerKind::TimeSignature => Some(&options.elements.time_label),
        MarkerKind::Bpm => Some(&options.elements.bpm),
        MarkerKind::Tempo { style: Some(style) } => options.elements.custom.get(style.as_str()),
        MarkerKind::Tempo { .. } => Some(&options.elements.tempo),
        MarkerKind::Touch => None,
    }
}

fn glyph_width(ctx: &LayoutContext, marker: &SystemMarker) -> f32 {
    let font = marker_font(&marker.kind, ctx.fonts);

    match &marker.glyph {
        MarkerGlyph::Text(text) => font.width(text),
        MarkerGlyph::Segno(0) => segno_width(ctx.fonts),
        MarkerGlyph::Segno(index) => {
            segno_width(ctx.fonts)
                + SUPERSCRIPT_GAP
                + ctx.fonts.label.script.width(&index.to_string())
        }
        MarkerGlyph::Touch(_) => touch_width(&marker.glyph, ctx.fonts),
    }
}

fn place_marker(
    ctx: &LayoutContext,
    geometry: &SystemGeometry,
    marker: &SystemMarker,
) -> PlacedMarker {
    let font = marker_font(&marker.kind, ctx.fonts);
    let width = glyph_width(ctx, marker);

    let underline = match &marker.glyph {
        MarkerGlyph::Text(text) => {
            marker_style(&marker.kind, ctx.options).and_then(|style| font.underline(style, text))
        }
        _ => None,
    };

    let fallback_x = if marker.unit >= 1.0 - FLOAT_ERROR {
        ctx.system.pulse_offsets[marker.pulse] + ctx.system.pulses[marker.pulse].pulse_width
    } else {
        geometry.note_x(marker.pulse, marker.unit)
    };

    let is_segno = matches!(&marker.glyph, MarkerGlyph::Segno(_));
    let x = match marker.kind {
        MarkerKind::Dynamic | MarkerKind::Touch => geometry
            .note_center(marker.pulse, marker.unit, None)
            .unwrap_or(fallback_x),
        MarkerKind::Mark if is_segno => geometry
            .note_center(marker.pulse, marker.unit, None)
            .unwrap_or(fallback_x),
        MarkerKind::Label { align, .. } => {
            let (start, end) = geometry
                .note_bounds(marker.pulse, marker.unit, None)
                .unwrap_or((fallback_x, fallback_x));

            match align {
                LabelAlign::Start => start,
                LabelAlign::Center => (start + end) / 2.0,
                LabelAlign::End => end,
            }
        }
        _ => fallback_x,
    };

    let anchor = if is_segno {
        TextAnchor::Start
    } else {
        match marker.kind {
            MarkerKind::TimeSignature => TextAnchor::Middle,
            MarkerKind::Key { .. } | MarkerKind::Tempo { .. } | MarkerKind::Bpm => {
                TextAnchor::Start
            }
            MarkerKind::Dynamic | MarkerKind::Touch => TextAnchor::Middle,
            MarkerKind::Jump => TextAnchor::End,
            MarkerKind::Mark if marker.unit >= 0.5 => TextAnchor::End,
            MarkerKind::Mark => TextAnchor::Middle,
            MarkerKind::Label { align, .. } => align.into(),
        }
    };

    let x = if is_segno {
        let center = marker_style(&marker.kind, ctx.options)
            .map(|style| x + (style.left() - style.right()) / 2.0)
            .unwrap_or(x);

        center - segno_width(ctx.fonts) / 2.0
    } else {
        marker_style(&marker.kind, ctx.options)
            .map(|style| anchor.align_x(x, style))
            .unwrap_or(x)
    };

    PlacedMarker {
        x,
        y: 0.0,
        kind: marker.kind.clone(),
        glyph: marker.glyph.clone(),
        width,
        underline,
        anchor,
        pulse: marker.pulse,
        unit: marker.unit,
        voice: marker.voice.clone(),
    }
}

fn stack_markers(ctx: &LayoutContext, mut markers: Vec<PlacedMarker>) -> MarkerLayout {
    let mut obstacles = Vec::new();

    for marker in &mut markers {
        let gap = ctx.options.system_layout.marker_gap;
        let mut rect = marker.rect(ctx.fonts);

        while let Some(obstacle) = obstacles.iter().find(|item| rect.intersects(item)) {
            let shift = rect.shift_above(obstacle, gap);
            marker.y -= shift;
            rect = marker.rect(ctx.fonts);
        }

        obstacles.push(rect);
    }

    let min_top = markers
        .iter()
        .map(|marker| marker.vertical_bounds(ctx.fonts).0)
        .fold(f32::INFINITY, f32::min);

    if min_top.is_finite() && min_top < 0.0 {
        for marker in &mut markers {
            marker.y -= min_top;
        }
    }

    spread_rows(ctx, &mut markers);

    let max_bottom = markers
        .iter()
        .map(|marker| marker.vertical_bounds(ctx.fonts).1)
        .fold(0.0, f32::max);

    let height = max_bottom + ctx.options.system_layout.marker_gap;

    MarkerLayout {
        markers,
        height,
        baseline: 0.0,
    }
}

fn spread_rows(ctx: &LayoutContext, markers: &mut [PlacedMarker]) {
    markers.sort_by(|lhs, rhs| {
        lhs.pulse
            .cmp(&rhs.pulse)
            .then(lhs.unit.total_cmp(&rhs.unit))
            .then(lhs.y.total_cmp(&rhs.y))
            .then(lhs.x.total_cmp(&rhs.x))
    });

    let mut start = 0;

    while start < markers.len() {
        let mut end = start + 1;

        while end < markers.len()
            && markers[start].same_note(&markers[end])
            && (markers[start].y - markers[end].y).abs() < FLOAT_ERROR
        {
            end += 1;
        }

        let gap = ctx.options.system_layout.marker_gap;

        spread_markers(&mut markers[start..end], gap);

        start = end;
    }
}

#[derive(Debug, Clone)]
pub struct PlacedMarker {
    pub kind: MarkerKind,
    pub glyph: MarkerGlyph,
    pub width: f32,
    pub underline: Option<TextUnderline>,
    pub anchor: TextAnchor,
    pub x: f32,
    pub y: f32,
    pub pulse: usize,
    pub unit: f32,
    pub voice: Option<VoiceInstance>,
}

impl PlacedMarker {
    fn same_note(&self, other: &Self) -> bool {
        self.pulse == other.pulse && (self.unit - other.unit).abs() < FLOAT_ERROR
    }

    pub fn horizontal_bounds(&self) -> (f32, f32) {
        match self.anchor {
            TextAnchor::Start => (self.x, self.x + self.width),
            TextAnchor::Middle => (self.x - self.width / 2.0, self.x + self.width / 2.0),
            TextAnchor::End => (self.x - self.width, self.x),
        }
    }

    pub fn vertical_bounds(&self, fonts: &Fonts) -> (f32, f32) {
        let font = marker_font(&self.kind, fonts);
        let mut top = self.y - font.ascent();
        let bottom = self.y + font.descent();

        if matches!(&self.glyph, MarkerGlyph::Segno(_)) {
            top = top.min(self.y - segno_height(fonts));
        }

        (top, bottom)
    }

    pub fn rect(&self, fonts: &Fonts) -> Rect {
        let (left, right) = self.horizontal_bounds();
        let (top, bottom) = self.vertical_bounds(fonts);

        Rect {
            left,
            right,
            top,
            bottom,
        }
    }
}

#[derive(Debug)]
pub struct MarkerLayout {
    pub markers: Vec<PlacedMarker>,
    pub height: f32,
    baseline: f32,
}

impl MarkerLayout {
    pub fn baseline(&self) -> f32 {
        self.baseline
    }

    pub fn find_dynamics(&self, voice_id: usize) -> Option<&PlacedMarker> {
        self.markers.iter().find(|marker| {
            marker.kind == MarkerKind::Dynamic
                && marker.voice.as_ref().map(|item| item.id) == Some(voice_id)
        })
    }

    pub fn find_endpoint(&self, span: &SystemSpan, at_end: bool) -> Option<&PlacedMarker> {
        let pulse = if at_end { span.end } else { span.start };

        self.markers.iter().find(|marker| {
            marker.voice.as_ref().map(|voice| voice.id)
                == span.voice.as_ref().map(|voice| voice.id)
                && marker.pulse == pulse
        })
    }

    pub fn ensure_height(&mut self, height: f32) {
        self.height = self.height.max(height);
    }

    pub fn reserve_height(&mut self, ctx: &LayoutContext, voltas: &[PlacedVolta]) {
        let fallback = if voltas.is_empty() {
            &ctx.fonts.label.mark
        } else {
            &ctx.fonts.label.volta
        };

        let baseline = self.bottom_baseline().unwrap_or_else(|| fallback.ascent());
        self.baseline = baseline;
        let gap = ctx.options.system_layout.marker_gap;

        if !voltas.is_empty() {
            self.ensure_height(baseline + ctx.fonts.label.volta.descent() + gap);
        }

        for span in &ctx.system.spans {
            let anchored = span.voice.is_some()
                || self.find_endpoint(span, false).is_some()
                || self.find_endpoint(span, true).is_some();

            if anchored {
                continue;
            }

            let font = if span.kind.is_tempo() {
                &ctx.fonts.label.tempo
            } else {
                &ctx.fonts.label.dynamic
            };

            self.ensure_height(baseline + font.descent() + gap);
        }
    }

    pub fn top_offset(
        &self,
        ctx: &LayoutContext,
        spans: &[PlacedSpan],
        voltas: &[PlacedVolta],
    ) -> f32 {
        let volta_font = &ctx.fonts.label.volta;
        let gap = ctx.options.system_layout.marker_gap;
        let bracket_half = volta_font.size() * VOLTA_BRACKET_HALF;
        let half_height = ctx.span_row_height() / 2.0;
        let mut min_top = 0.0f32;

        for marker in &self.markers {
            min_top = min_top.min(marker.rect(ctx.fonts).top);
        }

        for span in spans {
            min_top = min_top.min(span.center_y - half_height);
        }

        for volta in voltas {
            let (label, bracket) = volta.rects(volta.label_baseline, volta_font, gap, bracket_half);

            min_top = min_top.min(label.top).min(bracket.top);
        }

        -min_top
    }

    pub fn bottom_baseline(&self) -> Option<f32> {
        self.markers.iter().map(|marker| marker.y).reduce(f32::max)
    }
}
