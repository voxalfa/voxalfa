use voxalfa_core::ir::solfa::NoteKind;

use crate::model::{BridgeTone, VoiceInstance};

pub fn bridge_tone<'a>(
    tones: &'a [BridgeTone],
    voice: &VoiceInstance,
    step: usize,
) -> Option<&'a BridgeTone> {
    tones
        .iter()
        .find(|tone| tone.voice == voice.id && tone.step == step)
}

pub fn note_text(note: &NoteKind) -> (String, Option<i8>) {
    match note {
        NoteKind::Note(note) => (
            note.text(),
            if note.octave == 0 {
                None
            } else {
                Some(note.octave)
            },
        ),
        NoteKind::ProlongedNote => ("-".to_string(), None),
        NoteKind::EmptyNote => (String::new(), None),
    }
}

pub fn division_symbol(step: usize, clock: u8, factor: u8) -> &'static str {
    match (step, clock, factor) {
        (1, 1, 2) | (_, 2, 4) => ".",
        (1, 3, 4) => ".,",
        (_, 1, 4) | (_, 3, 4) => ",",
        (_, _, 3) => "‘",
        _ => "",
    }
}
