use crate::{
    ast::{
        solfa::{Note, PulseAccent},
        symbols::{ScopeId, SymbolId, VoiceId},
    },
    data_types::Voice,
    ir::utils::{UnderlineMarker, UnderlineRange},
};

#[derive(Debug)]
pub struct SolfaVoice {
    pub voice_id: VoiceId,
    pub role: Voice,
}

#[derive(Debug)]
pub struct SolfaLineIr {
    pub sid: ScopeId,
    pub voices: Vec<SolfaVoice>,
    pub unison: bool,
    pub pulses: Vec<PulseIr>,
}

impl SolfaLineIr {
    pub fn new(sid: ScopeId, voices: Vec<SolfaVoice>, unison: bool) -> Self {
        Self {
            sid,
            voices,
            unison,
            pulses: Vec::new(),
        }
    }

    pub fn has_voice(&self, voice_id: VoiceId) -> bool {
        self.voices.iter().any(|member| member.voice_id == voice_id)
    }

    pub fn fit_underlines(&mut self, underlines: &[UnderlineRange]) {
        let columns = self.pulses.iter_mut().flat_map(|p| &mut p.columns);

        for (column_idx, column) in columns.enumerate() {
            column.underline.left = underlines.iter().any(|u| u.start == column_idx);
            column.underline.right = underlines.iter().any(|u| u.end - 1 == column_idx);
        }
    }
}

#[derive(Debug)]
pub struct PulseIr {
    pub expanded: bool,
    pub sid: ScopeId,
    pub accent: PulseAccent,
    pub columns: Vec<PulseColumn>,
    pub factor: u8, // factor of the duration in pulse columns
}

impl PulseIr {
    pub fn new(sid: ScopeId, accent: PulseAccent) -> Self {
        Self {
            sid,
            accent,
            columns: Vec::new(),
            expanded: false,
            factor: 1,
        }
    }

    pub fn add_column(&mut self, note: NoteKind, sid: Option<SymbolId>) {
        self.columns.push(PulseColumn {
            note,
            sid,
            duration: 0,
            underline: UnderlineMarker::default(),
        });
    }

    pub fn set_length(&mut self, length: u8) {
        self.factor = length;
    }

    pub fn fit_durations(&mut self, durations: &[u8]) {
        for (i, duration) in durations.iter().enumerate() {
            if let Some(column) = self.columns.get_mut(i) {
                column.duration = *duration;
            }
        }
    }

    pub fn to_rest(&self) -> Self {
        Self {
            expanded: self.expanded,
            sid: self.sid,
            accent: self.accent,
            factor: self.factor,
            columns: self
                .columns
                .iter()
                .map(|column| PulseColumn {
                    duration: column.duration,
                    underline: UnderlineMarker::default(),
                    note: NoteKind::EmptyNote,
                    sid: None,
                })
                .collect(),
        }
    }
}

#[derive(Debug)]
pub struct PulseColumn {
    pub duration: u8,
    pub underline: UnderlineMarker,
    pub note: NoteKind,
    pub sid: Option<SymbolId>,
}

impl PulseColumn {
    pub fn is_empty(&self) -> bool {
        matches!(self.note, NoteKind::EmptyNote)
    }
}

#[derive(Debug)]
pub enum NoteKind {
    Note(Note),
    ProlongedNote,
    EmptyNote,
}
