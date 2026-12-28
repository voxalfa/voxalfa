use voxalfa_core::{
    ast::{
        directives::{BoxAssignment, SystemLayoutStyle},
        solfa::PulseAccent,
    },
    ir::solfa::{NoteKind, PulseIr},
};

use crate::{
    error::Result,
    fonts::Fonts,
    model::{
        BridgeTone, MarkerGlyph, MarkerKind, ResolvedScore, SpanKind, System, SystemPulse,
        VoiceInstance,
    },
    options::RenderOptions,
    renderer::{
        constants::*,
        context::LayoutContext,
        geometry::{SystemGeometry, column_unit},
        lyrics::PlacedLyric,
        systems::{SystemLayout, SystemRowKind, solfa_segments},
        text::{bridge_tone, division_symbol, note_text},
    },
    resolver::NoteMetrics,
};

use super::primitives::{
    BraceSide, Text, emit_brace, emit_line, emit_segno, emit_text, emit_touch, emit_underline,
};

pub fn emit_system(
    svg: &mut String,
    fonts: &Fonts,
    score: &ResolvedScore,
    placement: SystemPlacement<'_>,
    options: &RenderOptions,
) -> Result<()> {
    let system = &placement.system;

    let pulse_width = system
        .pulses
        .first()
        .map(|pulse| pulse.pulse_width)
        .unwrap_or(0.0);

    let system_offset = if system.stretched {
        0.0
    } else {
        placement.system.pickup_offset as f32 * pulse_width
    };

    let block = &options.system_layout.block;

    let origin_x = options.page_margin.left
        + block.left()
        + placement.left_padding
        + placement.body_offset
        + system_offset;

    let mut render =
        SystemEmitter::new(svg, fonts, placement, score.note_metrics, origin_x, options);

    render.emit()
}

pub struct SystemPlacement<'a> {
    pub system: &'a System<'a>,
    pub layout: &'a SystemLayout,
    pub body_offset: f32,
    pub left_padding: f32,
    pub y: f32,
    pub is_last_system: bool,
}

struct SystemEmitter<'a> {
    svg: &'a mut String,
    fonts: &'a Fonts,
    system: &'a System<'a>,
    layout: &'a SystemLayout,
    geometry: SystemGeometry<'a, 'a>,
    origin_x: f32,
    note_metrics: NoteMetrics,
    y: f32,
    is_last_system: bool,
    options: &'a RenderOptions,
}

impl<'a> SystemEmitter<'a> {
    fn new(
        svg: &'a mut String,
        fonts: &'a Fonts,
        placement: SystemPlacement<'a>,
        note_metrics: NoteMetrics,
        origin_x: f32,
        options: &'a RenderOptions,
    ) -> Self {
        let geometry = SystemGeometry::new(LayoutContext {
            system: placement.system,
            fonts,
            note_metrics,
            options,
        });

        Self {
            svg,
            fonts,
            system: placement.system,
            layout: placement.layout,
            geometry,
            origin_x,
            note_metrics,
            y: placement.y + placement.layout.offset,
            is_last_system: placement.is_last_system,
            options,
        }
    }

    fn emit(&mut self) -> Result<()> {
        self.emit_markers()?;
        self.emit_spans()?;
        self.emit_rows()?;
        self.emit_bars()?;
        self.emit_voltas()
    }

    fn emit_bars(&mut self) -> Result<()> {
        let y = self.y;
        let layout = self.layout;
        let segments = solfa_segments(&layout.rows, self.fonts, y);

        if segments.is_empty() {
            return Ok(());
        }

        let first_voice = layout
            .rows
            .iter()
            .find(|row| matches!(&row.kind, SystemRowKind::Voice(_)));

        if let Some(first_voice) = first_voice {
            let inset = self.fonts.text.note.size() * BARLINE_BLOCK_INSET;
            let top = y + first_voice.y + inset;
            let bottom = y + layout.height - layout.offset - inset;
            let layout_style = self.options.system_layout.layout;

            let (brace_top, brace_bottom) = match layout_style {
                SystemLayoutStyle::Classic => (top, bottom),
                SystemLayoutStyle::Simplified => segments
                    .first()
                    .zip(segments.last())
                    .map_or((top, bottom), |(first, last)| (first.0, last.1)),
            };

            let has_end_barline = self
                .system
                .pulses
                .last()
                .is_some_and(|pulse| pulse.section_break == Some(1.0));

            self.emit_barlines(top, bottom, &segments)?;

            self.emit_voice_braces(
                brace_top,
                brace_bottom,
                !self.is_last_system && !has_end_barline,
            )?;
        }

        Ok(())
    }

    fn emit_markers(&mut self) -> Result<()> {
        let layout = self.layout;
        let y = self.y;

        for marker in &layout.markers {
            let x = self.origin_x + marker.x;
            let baseline = y + marker.y;

            match &marker.glyph {
                MarkerGlyph::Text(text) => {
                    let node = Text {
                        x,
                        y: baseline,
                        text: text.as_str(),
                        class: marker_class(&marker.kind),
                        anchor: marker.anchor.as_str(),
                        underline: marker.underline,
                        ..Default::default()
                    };

                    emit_text(self.svg, &node)?;
                }
                MarkerGlyph::Segno(index) => emit_segno(self.svg, x, baseline, self.fonts, *index)?,
                MarkerGlyph::Touch(_) => {
                    emit_touch(self.svg, &marker.glyph, x, baseline, self.fonts)?
                }
            }
        }

        Ok(())
    }

    fn emit_spans(&mut self) -> Result<()> {
        let layout = self.layout;
        let y = self.y;

        for span in &layout.spans {
            let start_x = self.origin_x + span.start_x;
            let end_x = self.origin_x + span.end_x;

            if span.continuation {
                emit_line(
                    self.svg,
                    start_x,
                    y + span.center_y,
                    end_x,
                    y + span.center_y,
                    "span-dash",
                )?;
            } else if let Some(label) = &span.label {
                let (class, font, style) = if span.kind.is_tempo() {
                    (
                        "tempo-label",
                        &self.fonts.label.tempo,
                        &self.options.elements.tempo,
                    )
                } else {
                    (
                        "dynamic-label",
                        &self.fonts.label.dynamic,
                        &self.options.elements.dynamic,
                    )
                };

                let text = Text {
                    x: start_x,
                    y: y + span.baseline,
                    text: label,
                    class,
                    anchor: "start",
                    underline: font.underline(style, label),
                    ..Default::default()
                };

                emit_text(self.svg, &text)?;

                let dash_start = start_x + span.label_width + font.size() * SPAN_DASH_GAP;

                if dash_start < end_x {
                    emit_line(
                        self.svg,
                        dash_start,
                        y + span.center_y,
                        end_x,
                        y + span.center_y,
                        "span-dash",
                    )?;
                }
            } else {
                let center_y = y + span.center_y;
                let half = self.fonts.label.dynamic.size() * DYNAMIC_HAIRPIN_HEIGHT / 2.0;

                let (left_top, left_bottom, right_top, right_bottom) = match span.kind {
                    SpanKind::Cresc => (center_y, center_y, center_y - half, center_y + half),
                    _ => (center_y - half, center_y + half, center_y, center_y),
                };

                emit_line(
                    self.svg,
                    start_x,
                    left_top,
                    end_x,
                    right_top,
                    "dynamic-hairpin",
                )?;

                emit_line(
                    self.svg,
                    start_x,
                    left_bottom,
                    end_x,
                    right_bottom,
                    "dynamic-hairpin",
                )?;
            }
        }

        Ok(())
    }

    fn emit_rows(&mut self) -> Result<()> {
        let layout = self.layout;
        let style = &self.fonts.text;
        let y = self.y;

        for row in &layout.rows {
            match &row.kind {
                SystemRowKind::Voice(voice) => {
                    let voice_baseline = style.note.centered_baseline(y + row.y, row.height);

                    self.emit_voice_row(voice, voice_baseline)?;
                }
                SystemRowKind::Lyric { segments } => {
                    let lyric_baseline = style.lyric.centered_baseline(y + row.y, row.height);

                    self.emit_lyric_row(segments, lyric_baseline)?;
                }
            }
        }

        Ok(())
    }

    fn emit_voltas(&mut self) -> Result<()> {
        let layout = self.layout;
        let y = self.y;

        for volta in &layout.voltas {
            let start_x = self.origin_x + volta.start_x;
            let end_x = self.origin_x + volta.end_x;
            let line_y = y + volta.line_y;
            let tick = volta.label_baseline - volta.line_y;

            if !volta.open_start {
                let text = Text {
                    x: self.origin_x + volta.label_x,
                    y: y + volta.label_baseline,
                    text: &volta.label,
                    class: "volta-label",
                    anchor: "start",
                    ..Default::default()
                };

                emit_text(self.svg, &text)?;
                emit_line(self.svg, start_x, line_y, start_x, line_y + tick, "volta")?;
            }

            if !volta.open_end {
                emit_line(self.svg, end_x, line_y, end_x, line_y + tick, "volta")?;
            }

            emit_line(self.svg, start_x, line_y, end_x, line_y, "volta")?;
        }

        Ok(())
    }

    fn emit_voice_braces(&mut self, top: f32, bottom: f32, close: bool) -> Result<()> {
        let system = self.system;

        if bottom <= top {
            return Ok(());
        }

        let line_left = self.origin_x;

        let width = system
            .pulses
            .iter()
            .map(|pulse| pulse.pulse_width)
            .sum::<f32>();

        let line_right = self.origin_x + width;
        let size = self.fonts.text.note.size();
        let gap = size * BRACE_GAP;
        let half_width = size * BRACE_HALF_WIDTH;

        emit_brace(
            self.svg,
            line_left - gap - half_width,
            top,
            bottom,
            half_width,
            BraceSide::Left,
        )?;

        if close {
            emit_brace(
                self.svg,
                line_right + half_width,
                top,
                bottom,
                half_width,
                BraceSide::Right,
            )?;
        }

        Ok(())
    }

    fn emit_barlines(&mut self, top: f32, bottom: f32, segments: &[(f32, f32)]) -> Result<()> {
        let system = self.system;
        let origin_x = self.origin_x;
        let classic = self.options.system_layout.layout == SystemLayoutStyle::Classic;
        let mut first_barline = true;

        for (pulse_id, pulse) in system.pulses.iter().enumerate() {
            let x = origin_x + self.system.pulse_offsets[pulse_id];
            let volta_boundary = system
                .voltas
                .windows(2)
                .any(|pair| pair[0].end == pair[1].start && pair[1].start == pulse_id);

            if volta_boundary {
                self.emit_double_barline(x, top, bottom, segments, classic)?;
                first_barline = false;
            } else if pulse.measure_start && !pulse.double_bar {
                self.emit_barline(x, top, bottom, segments, classic, first_barline)?;
                first_barline = false;
            }

            if let Some(unit) = pulse.section_break {
                let end_x = x + pulse.pulse_width * unit;

                self.emit_double_barline(end_x, top, bottom, segments, classic)?;
                first_barline = false;
            }
        }

        Ok(())
    }

    fn emit_double_barline(
        &mut self,
        x: f32,
        top: f32,
        bottom: f32,
        segments: &[(f32, f32)],
        classic: bool,
    ) -> Result<()> {
        let gap = self.fonts.text.note.size() * DOUBLE_BARLINE_GAP;

        self.emit_barline(x - gap, top, bottom, segments, classic, true)?;
        self.emit_barline(x, top, bottom, segments, classic, true)
    }

    fn emit_barline(
        &mut self,
        x: f32,
        top: f32,
        bottom: f32,
        segments: &[(f32, f32)],
        classic: bool,
        continuous: bool,
    ) -> Result<()> {
        if classic {
            return emit_line(self.svg, x, top, x, bottom, "barline");
        }

        if continuous && let Some((first, last)) = segments.first().zip(segments.last()) {
            return emit_line(self.svg, x, first.0, x, last.1, "barline");
        }

        for &(start, end) in segments {
            emit_line(self.svg, x, start, x, end, "barline")?;
        }

        Ok(())
    }

    fn emit_voice_row(&mut self, voice: &VoiceInstance, baseline: f32) -> Result<()> {
        if let Some(label) = self.system.voice_labels.get(&voice.id) {
            let note_size = self.fonts.text.note.size();
            let style = &self.options.elements.voice_label;
            let x = self.origin_x
                - note_size * (BRACE_GAP + 2.0 * BRACE_HALF_WIDTH)
                - style.right();

            let node = Text {
                x,
                y: baseline + style.top() - style.bottom(),
                text: label,
                class: "voice-label",
                anchor: "end",
                ..Text::default()
            };

            emit_text(self.svg, &node)?;
        }

        let mut underline_start: Option<f32> = None;
        let mut last_note_end = self.origin_x;

        let note_offset = self.options.elements.note.left();
        let note_style = &self.options.elements.note;

        let underline_width = note_style
            .underline_stroke
            .unwrap_or(DEFAULT_UNDERLINE_STROKE);

        let underline_gap = note_style.underline_gap.unwrap_or(DEFAULT_UNDERLINE_GAP);
        let underline_y = baseline + self.fonts.text.note.descent() + underline_gap;

        for (pulse_id, pulse) in self.system.pulses.iter().enumerate() {
            let offset = self.system.pulse_offsets[pulse_id];
            let bridge_tones = &self.system.pulses[pulse_id].bridge_tones;

            let Some(voice_pulse) = find_voice(pulse, voice) else {
                let cell_x = self.origin_x + offset;
                self.emit_pulse_accent(pulse, cell_x, baseline)?;
                continue;
            };

            let usable_width = self.geometry.usable_width(pulse_id);

            let mut clock = 0;

            for (step, column) in voice_pulse.columns.iter().enumerate() {
                let start = column_unit(clock, voice_pulse.factor);
                let cell_x = self.origin_x + offset + start * usable_width;

                let lead = if step == 0
                    && (pulse.accent == PulseAccent::Strong || pulse.double_bar)
                {
                    self.note_metrics.barline_inset()
                } else {
                    self.note_metrics.lead
                };

                let mut note_start = cell_x + lead;
                let mut note_end = note_start;
                let mut symbol = "";

                if step == 0 {
                    self.emit_pulse_accent(pulse, cell_x, baseline)?;
                } else if !voice_pulse.expanded {
                    symbol = division_symbol(step, clock, voice_pulse.factor);
                }

                if !symbol.is_empty() {
                    let style = &self.options.elements.divider;
                    let width = self.fonts.text.divider.width(symbol);

                    let node = Text {
                        x: cell_x + self.note_metrics.lead - width / 2.0
                            + (style.left() - style.right()) / 2.0,
                        y: baseline + style.top() - style.bottom(),
                        text: symbol,
                        class: "divider-text",
                        anchor: "middle",
                        ..Text::default()
                    };

                    emit_text(self.svg, &node)?;
                }

                if !matches!(column.note, NoteKind::EmptyNote) {
                    let note_leading = self.note_metrics.leading_width(lead, &column.note);
                    let bridge = bridge_tone(bridge_tones, voice, step);
                    let bridge_advance = self.note_metrics.bridge_advance(bridge, self.fonts);
                    let glyph_start = cell_x + note_leading + note_offset + bridge_advance;
                    let note_id = format!("v{}:p{}:c{}", voice.id, voice_pulse.sid, step);

                    let note_bounds = self.emit_note(
                        &column.note,
                        glyph_start,
                        baseline,
                        &note_id,
                        bridge,
                        pulse.section_id,
                    )?;

                    note_start = note_bounds.0;
                    note_end = note_bounds.1;
                    last_note_end = note_end;
                }

                if column.underline.left {
                    underline_start = Some(note_start);
                }

                if column.underline.right
                    && let Some(start) = underline_start.take()
                {
                    emit_underline(
                        self.svg,
                        start,
                        underline_y,
                        note_end,
                        underline_y,
                        underline_width,
                    )?;
                }

                clock += column.duration;
            }
        }

        if let Some(start) = underline_start {
            emit_underline(
                self.svg,
                start,
                underline_y,
                last_note_end,
                underline_y,
                underline_width,
            )?;
        }

        Ok(())
    }

    fn emit_note(
        &mut self,
        note: &NoteKind,
        start: f32,
        baseline: f32,
        note_id: &str,
        bridge: Option<&BridgeTone>,
        section_id: usize,
    ) -> Result<(f32, f32)> {
        let (text, octave) = note_text(note);
        let width = self.fonts.text.note.width(&text);
        let center = start + width / 2.0;
        let end = start + width + self.options.elements.note.right();

        if let Some(bridge) = bridge {
            let style = &self.options.elements.note2;
            let advance = self.note_metrics.bridge_advance(Some(bridge), self.fonts);
            let x = start - advance;
            let y = baseline - self.fonts.text.note.size() * BRIDGE_OFFSET_FACTOR + style.top()
                - style.bottom();

            let node = Text {
                x,
                y,
                text: &bridge.text,
                class: "bridge-text",
                anchor: "start",
                data_note: Some(note_id),
                data_section: Some(section_id),
                ..Text::default()
            };

            emit_text(self.svg, &node)?;

            if bridge.octave != 0 {
                let style = &self.options.elements.octave2;
                let size = self.fonts.text.octave2.size();

                let x = x
                    + self.fonts.text.note2.width(&bridge.text)
                    + self.fonts.text.note.size() * BRIDGE_OCTAVE_GAP;

                let y = if bridge.octave > 0 {
                    y - size * BRIDGE_OCTAVE_UP_FACTOR
                } else {
                    y + size * BRIDGE_OCTAVE_DOWN_FACTOR
                };

                let text = bridge.octave.abs().to_string();

                let node = Text {
                    x,
                    y: y + style.top() - style.bottom(),
                    text: &text,
                    class: "bridge-octave-text",
                    anchor: "start",
                    data_note: Some(note_id),
                    data_section: Some(section_id),
                    ..Text::default()
                };

                emit_text(self.svg, &node)?;
            }
        }

        let node = Text {
            x: center,
            y: baseline,
            text: &text,
            class: "note-text",
            anchor: "middle",
            data_note: Some(note_id),
            data_section: Some(section_id),
            ..Text::default()
        };

        emit_text(self.svg, &node)?;

        if let Some(octave) = octave {
            let style = &self.options.elements.octave;

            let x = center
                + width / 2.0
                + self.fonts.text.note.size() * OCTAVE_GAP
                + (style.left() - style.right()) / 2.0;

            let y = if octave > 0 {
                baseline - self.fonts.text.note.size() * OCTAVE_UP_FACTOR
            } else {
                baseline + self.fonts.text.note.size() * OCTAVE_DOWN_FACTOR
            };

            let text = octave.abs().to_string();

            let node = Text {
                x,
                y: y + style.top() - style.bottom(),
                text: &text,
                class: "octave-text",
                anchor: "middle",
                data_note: Some(note_id),
                data_section: Some(section_id),
                ..Text::default()
            };

            emit_text(self.svg, &node)?;
        }

        Ok((start, end))
    }

    fn emit_pulse_accent(&mut self, pulse: &SystemPulse, cell_x: f32, baseline: f32) -> Result<()> {
        if pulse.double_bar {
            return Ok(());
        }

        let fonts = self.fonts;
        let lead = self.note_metrics.lead;

        match pulse.accent {
            PulseAccent::Strong => {}
            PulseAccent::Medium => {
                let x = cell_x + lead / 2.0;
                let note_center = fonts.text.note.line_center(baseline);
                let half = fonts.text.note.size() / 2.0;

                emit_line(
                    self.svg,
                    x,
                    note_center - half,
                    x,
                    note_center + half,
                    "medium-accent",
                )?;
            }
            PulseAccent::Weak => {
                let style = &self.options.elements.divider;

                let node = Text {
                    x: cell_x + lead / 2.0 + (style.left() - style.right()) / 2.0,
                    y: baseline + style.top() - style.bottom(),
                    text: ":",
                    class: "divider-text",
                    anchor: "middle",
                    ..Text::default()
                };

                emit_text(self.svg, &node)?;
            }
        }

        Ok(())
    }

    fn emit_lyric_row(&mut self, segments: &[PlacedLyric], baseline: f32) -> Result<()> {
        let font = &self.fonts.text.lyric;
        let style = &self.options.elements.lyrics;
        let underline_width = style.underline_stroke.unwrap_or(DEFAULT_UNDERLINE_STROKE);
        let underline_y =
            baseline + font.descent() + style.underline_gap.unwrap_or(DEFAULT_UNDERLINE_GAP);
        let mut underline_start = None;

        for segment in segments {
            let x = self.origin_x + segment.x;

            let node = Text {
                x,
                y: baseline,
                text: &segment.text,
                class: "lyrics-text",
                anchor: "start",
                ..Text::default()
            };

            emit_text(self.svg, &node)?;

            for &offset in &segment.underlines {
                let offset_x = x + offset;

                if let Some(start) = underline_start.take() {
                    emit_underline(
                        self.svg,
                        start,
                        underline_y,
                        offset_x,
                        underline_y,
                        underline_width,
                    )?;
                } else {
                    underline_start = Some(offset_x);
                }
            }
        }

        Ok(())
    }
}

fn find_voice<'a>(pulse: &SystemPulse<'a>, voice: &VoiceInstance) -> Option<&'a PulseIr> {
    pulse.groups.iter().find_map(|group| {
        group
            .rows
            .iter()
            .find(|unit| unit.voice.id == voice.id)
            .map(|unit| unit.pulse)
    })
}

fn marker_class(marker: &MarkerKind) -> &str {
    match marker {
        MarkerKind::Dynamic => "dynamic-label",
        MarkerKind::Jump => "jump-label",
        MarkerKind::Mark => "mark-label",
        MarkerKind::TimeSignature => "time-label",
        MarkerKind::Touch => "marker",
        MarkerKind::Bpm => "bpm-label",
        MarkerKind::Key { style } => style.as_deref().unwrap_or("key-label"),
        MarkerKind::Tempo { style } => style.as_deref().unwrap_or("tempo-label"),
        MarkerKind::Label { style, .. } => style.as_deref().unwrap_or("mark-label"),
    }
}
