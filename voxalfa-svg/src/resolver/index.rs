use voxalfa_core::{ir::PulseView, validation::event::FLOAT_ERROR};

#[derive(Clone, Copy)]
pub struct IndexedNote {
    pub pulse: usize,
    pub rel_index: f32,
    pub abs_index: f32,
    pub duration: f32,
}

#[derive(Clone, Copy)]
pub struct RelativeIndex {
    pub pulse: usize,
    pub unit: f32,
}

pub fn make_indexed_notes<'a>(views: impl Iterator<Item = &'a PulseView>) -> Vec<IndexedNote> {
    let mut positions = Vec::new();
    let mut abs_offset = 0.0;

    for (pulse_id, view) in views.enumerate() {
        let mut rel_offset = 0.0;

        for &duration in &view.durations {
            let duration = duration as f32 / view.factor as f32;

            positions.push(IndexedNote {
                pulse: pulse_id,
                abs_index: abs_offset,
                rel_index: rel_offset,
                duration,
            });

            rel_offset += duration;
            abs_offset += duration;
        }
    }

    positions
}

pub fn resolve_index(positions: &[IndexedNote], index: f32, after: bool) -> Option<RelativeIndex> {
    positions.iter().find_map(|note| {
        ((note.abs_index - index).abs() < FLOAT_ERROR).then(|| {
            let mut unit = note.rel_index + if after { note.duration } else { 0.0 };

            if after && (unit - 1.0).abs() < 1e-3 {
                unit = 1.0;
            }

            RelativeIndex {
                pulse: note.pulse,
                unit,
            }
        })
    })
}
