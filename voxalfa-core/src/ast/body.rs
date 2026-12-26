use crate::ast::{
    directives::SectionDirective,
    lyrics::LyricLine,
    params::{SectionParams, SubSectionParams},
    solfa::{LineVoice, SolfaLine},
    symbols::{ScopeId, VoiceId},
};

#[derive(Debug, Default)]
pub struct Body {
    pub sid: ScopeId,
    pub sections: Vec<Section>,
}

impl Body {
    pub fn new(sid: ScopeId) -> Self {
        Self {
            sid,
            ..Default::default()
        }
    }
}

#[derive(Debug, Default)]
pub struct Section {
    pub sid: ScopeId,
    pub items: Vec<SubSection>,
    pub params: SectionParams,
    pub directives: SectionDirective,
}

impl Section {
    pub fn new(sid: ScopeId) -> Self {
        Self {
            sid,
            ..Default::default()
        }
    }

    pub fn resolve_voices(&self, selected: &[VoiceId]) -> Vec<Vec<VoiceId>> {
        let mut cursor = 0;
        let mut voices = Vec::new();

        for sub_section in &self.items {
            let group = sub_section.params.unison.as_ref().map(|group| {
                group
                    .value
                    .iter()
                    .map(|item| item.value.saturating_sub(1))
                    .collect::<Vec<_>>()
            });

            for line in &sub_section.solfa {
                let ids = match line.voice.value {
                    LineVoice::Single(_) => {
                        vec![selected.get(cursor).copied().unwrap_or(cursor)]
                    }
                    LineVoice::Group => group
                        .clone()
                        .unwrap_or_else(|| selected.get(cursor..).unwrap_or_default().to_vec()),
                };

                cursor += ids.len();
                voices.push(ids);
            }
        }

        voices
    }
}

#[derive(Debug, Default)]
pub struct SubSection {
    pub id: usize,
    pub sid: ScopeId,
    pub params: SubSectionParams,
    pub solfa: Vec<SolfaLine>,
    pub lyrics: Vec<LyricLine>,
}

impl SubSection {
    pub fn new(sid: ScopeId) -> Self {
        Self {
            sid,
            ..Default::default()
        }
    }
}
