use voxalfa_core::{
    ast::{directives::BoxAssignment, solfa::PulseAccent},
    data_types::Touch,
    ir::solfa::{NoteKind, PulseIr},
};

use crate::{
    RenderOptions,
    fonts::Fonts,
    glyph::{
        FERMATA_WIDTH_SCALE, MARCATO_WIDTH_SCALE, SEGNO_HEIGHT, SEGNO_WIDTH, STACCATO_WIDTH_SCALE,
        TOUCH_SIZE_RATIO,
    },
    model::{MarkerGlyph, System, SystemPulse, VoiceInstance},
    renderer::{
        constants::NOTE_EXTRA,
        text::{bridge_tone, note_text},
    },
    resolver::NoteMetrics,
};

use super::context::LayoutContext;

pub fn system_width(system: &System) -> f32 {
    let pulses_width = system
        .pulses
        .iter()
        .map(|pulse| pulse.pulse_width)
        .sum::<f32>();

    if system.stretched {
        return pulses_width;
    }

    let leading_width = system
        .pulses
        .first()
        .map(|pulse| pulse.pulse_width)
        .unwrap_or(0.0)
        * system.pickup_offset as f32;

    leading_width + pulses_width
}

pub fn segno_width(fonts: &Fonts) -> f32 {
    fonts.text.note.size() * SEGNO_WIDTH / SEGNO_HEIGHT
}

pub fn segno_height(fonts: &Fonts) -> f32 {
    segno_width(fonts) * SEGNO_HEIGHT / SEGNO_WIDTH
}

pub fn touch_width(glyph: &MarkerGlyph, fonts: &Fonts) -> f32 {
    let size = fonts.text.note.size() * TOUCH_SIZE_RATIO;

    match glyph {
        MarkerGlyph::Touch(Touch::Fermata) => size * FERMATA_WIDTH_SCALE,
        MarkerGlyph::Touch(Touch::Staccato) => size * STACCATO_WIDTH_SCALE,
        MarkerGlyph::Touch(Touch::Marcato) => size * MARCATO_WIDTH_SCALE,
        _ => 0.0,
    }
}

pub const FLOAT_ERROR: f32 = 0.001;

pub fn column_unit(clock: u8, factor: u8) -> f32 {
    clock as f32 / factor as f32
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

pub struct SystemGeometry<'a, 'b> {
    system: &'a System<'b>,
    fonts: &'a Fonts,
    note_metrics: NoteMetrics,
    usable_widths: Vec<f32>,
    options: &'a RenderOptions,
}

impl<'a, 'b> SystemGeometry<'a, 'b> {
    pub fn new(ctx: LayoutContext<'a, 'b>) -> Self {
        let options = ctx.options;

        let usable_widths = ctx
            .system
            .pulses
            .iter()
            .map(|pulse| Self::compute_usable_width(pulse, ctx.fonts, ctx.note_metrics, options))
            .collect();

        Self {
            system: ctx.system,
            fonts: ctx.fonts,
            note_metrics: ctx.note_metrics,
            usable_widths,
            options,
        }
    }

    pub fn usable_width(&self, pulse_id: usize) -> f32 {
        self.usable_widths[pulse_id]
    }

    pub fn note_x(&self, pulse_id: usize, unit: f32) -> f32 {
        self.system.pulse_offsets[pulse_id]
            + self.note_metrics.lead
            + unit * self.usable_widths[pulse_id]
    }

    pub fn note_center(
        &self,
        pulse_id: usize,
        unit: f32,
        voice: Option<&VoiceInstance>,
    ) -> Option<f32> {
        self.note_bounds(pulse_id, unit, voice)
            .map(|(start, end)| (start + end) / 2.0)
    }

    pub fn note_bounds(
        &self,
        pulse_id: usize,
        unit: f32,
        voice: Option<&VoiceInstance>,
    ) -> Option<(f32, f32)> {
        let pulse = self.system.pulses.get(pulse_id)?;
        let usable_width = self.usable_widths[pulse_id];
        let note = &self.options.elements.note;

        let voices = match voice {
            Some(voice) => vec![voice],
            None => self.system.voices.iter().collect(),
        };

        for voice in voices {
            let Some(voice_pulse) = find_voice(pulse, voice) else {
                continue;
            };

            let total = voice_pulse.factor as f32;
            let mut clock = 0;

            for (step, column) in voice_pulse.columns.iter().enumerate() {
                let start = clock as f32 / total;
                let start_unit = column_unit(clock, voice_pulse.factor);

                clock += column.duration;

                let end = clock as f32 / total;
                let is_last = step + 1 == voice_pulse.columns.len();

                if unit + FLOAT_ERROR >= start
                    && (unit < end - FLOAT_ERROR || (is_last && unit <= end + FLOAT_ERROR))
                {
                    if matches!(column.note, NoteKind::EmptyNote) {
                        continue;
                    }

                    let (text, _) = note_text(&column.note);
                    let glyph_width = self.fonts.text.note.width(&text);

                    let lead = match (step, pulse.accent) {
                        (0, PulseAccent::Strong) => self.note_metrics.barline_inset(),
                        (0, _) if pulse.double_bar => self.note_metrics.barline_inset(),
                        _ => self.note_metrics.lead,
                    };

                    let leading = self.note_metrics.leading_width(lead, &column.note);
                    let bridge = bridge_tone(&pulse.bridge_tones, voice, step);
                    let bridge_advance = self.note_metrics.bridge_advance(bridge, self.fonts);

                    let start_x = self.system.pulse_offsets[pulse_id]
                        + start_unit * usable_width
                        + leading
                        + bridge_advance
                        + note.left();

                    return Some((start_x, start_x + glyph_width + note.right()));
                }
            }
        }

        None
    }

    fn compute_usable_width(
        pulse: &SystemPulse,
        fonts: &Fonts,
        note_metrics: NoteMetrics,
        options: &RenderOptions,
    ) -> f32 {
        let note = &options.elements.note;
        let mut usable = pulse.pulse_width;

        for group in &pulse.groups {
            for unit in &group.rows {
                let mut clock = 0;

                for (step, column) in unit.pulse.columns.iter().enumerate() {
                    let start = column_unit(clock, unit.pulse.factor);

                    clock += column.duration;

                    if start == 0.0 {
                        continue;
                    }

                    let bridge = bridge_tone(&pulse.bridge_tones, &unit.voice, step);
                    let extent =
                        note_metrics.extent_with(note_metrics.lead, &column.note, bridge, fonts);
                    let available = pulse.pulse_width - extent - note.x_space() - NOTE_EXTRA;

                    usable = usable.min(available / start);
                }
            }
        }

        usable.max(0.0)
    }
}
