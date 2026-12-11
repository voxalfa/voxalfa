use voxalfa_core::{
    ast::solfa::PulseAccent,
    ir::{
        SectionIr,
        solfa::{NoteKind, PulseIr},
    },
};

use crate::{
    fonts::Fonts,
    renderer::{
        constants::{NOTE_EXTRA_RATIO, OCTAVE_GAP, STRONG_PULSE_INSET_RATIO},
        text::note_text,
    },
};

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

    pub fn barline_inset(&self) -> f32 {
        self.lead * STRONG_PULSE_INSET_RATIO
    }

    pub fn leading_width(&self, lead: f32, note: &NoteKind) -> f32 {
        match note {
            NoteKind::ProlongedNote => lead + self.space,
            _ => lead,
        }
    }

    pub fn resolve_pulse_width(&self, sections: &[SectionIr], fonts: &Fonts) -> f32 {
        let note = &fonts.text.note;
        let extra = note.size() * NOTE_EXTRA_RATIO;
        let min_width = note.width("ma") + fonts.text.octave.width("2");

        sections
            .iter()
            .flat_map(|s| &s.items)
            .flat_map(|s| &s.solfa)
            .flat_map(|s| &s.pulses)
            .map(|p| self.compute_pulse_width(p, fonts, extra))
            .fold(min_width, f32::max)
    }

    pub fn extent(&self, note: &NoteKind, fonts: &Fonts) -> f32 {
        self.extent_with(self.lead, note, fonts)
    }

    pub fn extent_with(&self, lead: f32, note: &NoteKind, fonts: &Fonts) -> f32 {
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

                lead + base + octave
            }
            NoteKind::ProlongedNote => lead + self.space + self.dash,
            NoteKind::EmptyNote => lead,
        }
    }

    fn compute_pulse_width(&self, pulse: &PulseIr, fonts: &Fonts, extra: f32) -> f32 {
        pulse
            .columns
            .iter()
            .enumerate()
            .map(|(index, c)| {
                let lead = match (index, pulse.accent) {
                    (0, PulseAccent::Strong) => self.barline_inset(),
                    _ => self.lead,
                };

                self.extent_with(lead, &c.note, fonts) + extra
            })
            .sum::<f32>()
    }
}
