use std::collections::BTreeMap;

use voxalfa_core::{ast::solfa::PulseAccent, ir::solfa::NoteKind};

use crate::{
    fonts::Fonts,
    model::{BridgeTone, PulseNoteUnit, PulseStack},
    renderer::{
        constants::{
            BRIDGE_GAP, BRIDGE_OCTAVE_GAP, LEAD_EXTRA, NOTE_EXTRA, OCTAVE_GAP,
            STRONG_PULSE_INSET_RATIO,
        },
        text::{bridge_tone, note_text},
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
            lead: note.width("!").max(note.width(":")) + LEAD_EXTRA,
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

    pub fn build_pulse_map(
        &self,
        pulses: &[PulseStack],
        fonts: &Fonts,
        extra_padding: f32,
    ) -> BTreeMap<usize, f32> {
        let note = &fonts.text.note;
        let min_width = note.width("ma") + fonts.text.octave.width("2") + extra_padding;
        let mut map: BTreeMap<usize, f32> = BTreeMap::new();

        for pulse in pulses {
            let index = pulse.time.top.into();
            let entry = map.entry(index).or_insert(min_width);

            for group in &pulse.groups {
                for unit in &group.rows {
                    let width = self.compute_pulse_width(pulse, unit, fonts);

                    *entry = entry.max(width + extra_padding);
                }
            }
        }

        map
    }

    fn compute_pulse_width(&self, pulse: &PulseStack, unit: &PulseNoteUnit, fonts: &Fonts) -> f32 {
        unit.pulse
            .columns
            .iter()
            .enumerate()
            .map(|(step, column)| {
                let lead = match (step, pulse.accent) {
                    (0, PulseAccent::Strong) => self.barline_inset(),
                    (0, _) if pulse.double_bar => self.barline_inset(),
                    _ => self.lead,
                };

                let bridge = bridge_tone(&pulse.bridge_tones, &unit.voice, step);

                self.extent_with(lead, &column.note, bridge, fonts) + NOTE_EXTRA
            })
            .sum::<f32>()
    }

    pub fn bridge_advance(&self, bridge: Option<&BridgeTone>, fonts: &Fonts) -> f32 {
        let Some(bridge) = bridge else { return 0.0 };

        let octave = if bridge.octave == 0 {
            0.0
        } else {
            fonts.text.octave2.width(&bridge.octave.abs().to_string())
                + fonts.text.note.size() * BRIDGE_OCTAVE_GAP
        };

        fonts.text.note2.width(&bridge.text) + octave + fonts.text.note.size() * BRIDGE_GAP
    }

    pub fn extent_with(
        &self,
        lead: f32,
        note: &NoteKind,
        bridge: Option<&BridgeTone>,
        fonts: &Fonts,
    ) -> f32 {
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

                let bridge = self.bridge_advance(bridge, fonts);

                lead + bridge + base + octave
            }
            NoteKind::ProlongedNote => lead + self.space + self.dash,
            NoteKind::EmptyNote => lead,
        }
    }
}
