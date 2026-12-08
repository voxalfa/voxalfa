use voxalfa_core::{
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
    renderer::text::note_text,
};

use super::{constants::*, context::LayoutContext};

pub fn system_width(system: &System) -> f32 {
    let leading_width = system
        .pulses
        .first()
        .map(|pulse| pulse.pulse_width)
        .unwrap_or(0.0)
        * system.pulse_offset as f32;

    let pulses_width = system
        .pulses
        .iter()
        .map(|pulse| pulse.pulse_width)
        .sum::<f32>();

    leading_width + pulses_width
}

#[derive(Debug, Clone, Copy)]
pub struct NoteMetrics {
    pub lead: f32,
    pub space: f32,
    pub dash: f32,
}

impl NoteMetrics {
    pub fn new(fonts: &Fonts) -> Self {
        let note = &fonts.text.note;

        Self {
            lead: note
                .width(".,")
                .max(note.width("!"))
                .max(note.width(":"))
                .max(4.0),
            space: note.width(" "),
            dash: note.width("-"),
        }
    }

    pub fn leading(&self, note: &NoteKind) -> f32 {
        match note {
            NoteKind::ProlongedNote => self.lead + self.space,
            _ => self.lead,
        }
    }

    pub fn extent(&self, note: &NoteKind, fonts: &Fonts) -> f32 {
        match note {
            NoteKind::Note(_) => {
                let (text, octave) = note_text(note);
                let base = fonts.text.note.width(&text);

                let octave = octave
                    .map(|octave| {
                        fonts.text.octave.width(&octave.abs().to_string()) / 2.0
                            + fonts.text.note.size() * OCTAVE_GAP
                    })
                    .unwrap_or(0.0);

                self.lead + base + octave
            }
            NoteKind::ProlongedNote => self.lead + self.space + self.dash,
            NoteKind::EmptyNote => self.lead,
        }
    }
}

pub fn note_width(fonts: &Fonts) -> f32 {
    const BASES: [&str; 7] = ["d", "r", "m", "f", "s", "l", "t"];
    const VARIATIONS: [&str; 3] = ["", "i", "a"];

    let note = &fonts.text.note;

    BASES
        .iter()
        .flat_map(|base| {
            VARIATIONS
                .iter()
                .map(move |variation| format!("{base}{variation}"))
        })
        .map(|text| note.width(&text))
        .fold(note.width("-"), f32::max)
}

pub fn segno_width(fonts: &Fonts) -> f32 {
    fonts.text.note.size() * SEGNO_WIDTH / SEGNO_HEIGHT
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

fn find_voice<'a>(pulse: &SystemPulse<'a>, voice: VoiceInstance) -> Option<&'a PulseIr> {
    pulse.groups.iter().find_map(|sub| {
        sub.rows
            .iter()
            .find(|(current, _)| current.id == voice.id)
            .map(|(_, voice_pulse)| *voice_pulse)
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
        voice: Option<VoiceInstance>,
    ) -> Option<f32> {
        self.note_bounds(pulse_id, unit, voice)
            .map(|(start, end)| (start + end) / 2.0)
    }

    pub fn note_bounds(
        &self,
        pulse_id: usize,
        unit: f32,
        voice: Option<VoiceInstance>,
    ) -> Option<(f32, f32)> {
        let pulse = self.system.pulses.get(pulse_id)?;
        let usable_width = self.usable_widths[pulse_id];
        let note = &self.options.elements.note;

        let voices = match voice {
            Some(voice) => vec![voice],
            None => self.system.voices.clone(),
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
                    let leading = self.note_metrics.leading(&column.note);

                    let start_x = self.system.pulse_offsets[pulse_id]
                        + start_unit * usable_width
                        + leading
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

        for sub in &pulse.groups {
            for (_, voice_pulse) in &sub.rows {
                let mut clock = 0;

                for column in &voice_pulse.columns {
                    let start = column_unit(clock, voice_pulse.factor);

                    clock += column.duration;

                    if start == 0.0 {
                        continue;
                    }

                    let extent = note_metrics.extent(&column.note, fonts);

                    let available = pulse.pulse_width
                        - extent
                        - note.x_space()
                        - options.system_layout.pulse_padding;

                    usable = usable.min(available / start);
                }
            }
        }

        usable
    }
}
