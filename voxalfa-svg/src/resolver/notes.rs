use voxalfa_core::ir::{SectionIr, solfa::NoteKind};

use crate::{
    fonts::Fonts,
    renderer::{
        constants::{NOTE_EXTRA_RATIO, OCTAVE_GAP},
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

    pub fn leading(&self, note: &NoteKind) -> f32 {
        match note {
            NoteKind::ProlongedNote => self.lead + self.space,
            _ => self.lead,
        }
    }

    pub fn resolve_pulse_width(&self, sections: &[SectionIr], fonts: &Fonts) -> f32 {
        let extra = fonts.text.note.size() * NOTE_EXTRA_RATIO;

        sections
            .iter()
            .flat_map(|s| &s.items)
            .flat_map(|s| &s.solfa)
            .flat_map(|s| &s.pulses)
            .map(|p| {
                p.columns
                    .iter()
                    .map(|c| self.extent(&c.note, fonts) + extra)
                    .sum::<f32>()
            })
            .fold(0.0, f32::max)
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
