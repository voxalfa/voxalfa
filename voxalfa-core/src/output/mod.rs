pub mod dynamics;
pub mod evaluator;
pub mod event;
pub mod lyrics;
pub mod metrics;
pub mod tempo;
pub mod voice;

use tree_sitter::Tree;

use crate::{
    ast::{
        header::Header,
        solfa::PulseAccent,
        symbols::{SymbolTree, VoiceId},
    },
    diagnostics::types::Diagnostic,
    ir::{BodyIr, PulseView, lyrics::LyricLineIr},
    output::{
        event::TimelineMap,
        voice::{LyricContext, LyricMatch, NoteContext, VoiceLine},
    },
};

pub const MIN_COLUMN_WIDTH: u8 = 4;

#[derive(Debug, Default)]
pub struct FinalOutput {
    pub tree: Option<Tree>,
    pub symbols: SymbolTree,
    pub header: Header,
    pub body: BodyIr,
    pub diagnostics: Vec<Diagnostic>,
    pub timelines: TimelineMap,
}

impl FinalOutput {
    pub fn with_tree(mut self, tree: Tree) -> Self {
        self.tree = Some(tree);
        self
    }

    pub fn has_error(&self) -> bool {
        self.diagnostics.iter().any(|d| d.is_error())
    }

    pub fn has_syntax_error(&self) -> bool {
        self.diagnostics.iter().any(|d| d.is_syntactic())
    }

    pub fn resolve_pulse_metrics(&self) -> PulseMetrics {
        let mut max_columns = 1;
        let mut max_factor = 1;

        let flat_pulses = self
            .body
            .sections
            .iter()
            .flat_map(|s| &s.items)
            .flat_map(|s| &s.solfa)
            .flat_map(|s| &s.pulses);

        for pulse in flat_pulses {
            max_columns = max_columns.max(pulse.columns.len());
            max_factor = max_factor.max(pulse.factor);
        }

        PulseMetrics {
            max_columns,
            max_factor,
        }
    }

    pub fn build_voice_line(&self, voice_id: VoiceId) -> VoiceLine<'_> {
        let mut notes = Vec::new();
        let mut timeline = Vec::new();
        let verse_count = self
            .header
            .get_metadata(|metadata| &metadata.verses)
            .copied()
            .unwrap_or_default();

        for (section_id, section) in self.body.sections.iter().enumerate() {
            let mut sub_section_id = None;

            for (id, sub) in section.items.iter().enumerate() {
                if sub.solfa.iter().any(|line| line.has_voice(voice_id)) {
                    sub_section_id = Some(id);
                    break;
                }
            }

            if sub_section_id.is_none() {
                sub_section_id = section.items.iter().position(|sub| !sub.solfa.is_empty());
            }

            let Some(sub_section_id) = sub_section_id else {
                continue;
            };

            let sub_section = &section.items[sub_section_id];

            let line = sub_section
                .solfa
                .iter()
                .find(|line| line.has_voice(voice_id));

            let (pulses, lyrics) = match line {
                Some(line) => (line.pulses.as_slice(), sub_section.lyrics.as_slice()),
                None => (section.rests.as_slice(), &[][..]),
            };

            if let Some(partial) = self.timelines.get(sub_section.sid) {
                timeline.extend(partial);
            }

            let mut lyric_id: usize = 0;

            for (id, pulse) in pulses.iter().enumerate() {
                let view = &sub_section.views[id];

                for (col_id, note) in pulse.columns.iter().enumerate() {
                    let measure_start = pulse.accent == PulseAccent::Strong && col_id == 0;

                    let lyrics = if note.is_empty() {
                        Vec::new()
                    } else {
                        resolve_note_lyrics(col_id, lyric_id, lyrics, verse_count, view)
                    };

                    notes.push(NoteContext {
                        column: note,
                        factor: pulse.factor,
                        lyrics,
                        measure_start,
                        section_id,
                        sub_section_id,
                        pulse_sid: pulse.sid,
                        pulse_accent: pulse.accent,
                        column_id: col_id,
                    });

                    if view.factor > 1 {
                        lyric_id += 1
                    }
                }

                if view.factor == 1 {
                    lyric_id += 1;
                }
            }
        }

        VoiceLine::new(voice_id, notes, timeline)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct PulseMetrics {
    pub max_columns: usize,
    pub max_factor: u8,
}

fn resolve_note_lyrics(
    col_id: usize,
    lyric_id: usize,
    lyrics: &[LyricLineIr],
    verse_count: usize,
    view: &PulseView,
) -> Vec<LyricContext> {
    let mut result = Vec::new();

    for (verse_id, line) in lyrics.iter().enumerate() {
        let mut span = 0;

        for (index, lyric) in line.columns.iter().enumerate() {
            let diff = lyric_id.checked_sub(span);

            let match_kind = if diff.is_none() {
                Some(LyricMatch::Extended)
            } else if lyric_id == 0 || diff == Some(0) {
                if view.factor == 1 && col_id > 0 {
                    Some(LyricMatch::Implicit)
                } else {
                    Some(LyricMatch::Exact)
                }
            } else {
                None
            };

            if let Some(match_kind) = match_kind {
                let operator = line.operators.get(index).map(|op| op.value);
                let is_shared = line.kind.is_shared();
                let end = if is_shared { verse_count } else { 1 };

                for i in 1..=end {
                    result.push(LyricContext {
                        verse: verse_id + i,
                        sid: lyric.sid,
                        match_kind,
                        operator,
                        kind: line.kind,
                    });
                }

                break;
            }

            span += lyric.span;
        }
    }

    result
}
