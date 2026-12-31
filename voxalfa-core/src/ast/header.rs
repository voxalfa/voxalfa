use crate::{
    ast::{
        directives::HeaderDirective,
        params::InitialParams,
        parser::Parser,
        symbols::{Field, FieldAssign, ScopeId, SymbolRef, VoiceId},
    },
    data_types::List,
    diagnostics::types::DiagnosticKind,
    ir::lyrics::LyricLineIr,
    ts_utils::types::AssignmentData,
};

#[derive(Debug, Default)]
pub struct Header {
    pub sid: ScopeId,
    pub metadata: HeaderMetadata,
    pub params: InitialParams,
    pub directives: HeaderDirective,
}

impl Header {
    pub fn new(scope_id: ScopeId) -> Self {
        Self {
            sid: scope_id,
            ..Default::default()
        }
    }

    pub fn get_metadata<F, T>(&self, func: F) -> Option<&T>
    where
        F: Fn(&HeaderMetadata) -> &Option<SymbolRef<T>>,
    {
        func(&self.metadata).as_ref().map(|f| &f.value)
    }

    pub fn get_params<F, T>(&self, func: F) -> Option<&T>
    where
        F: Fn(&InitialParams) -> &Option<SymbolRef<T>>,
    {
        func(&self.params).as_ref().map(|f| &f.value)
    }

    pub fn collect_meta_list<F, T>(&self, f: F) -> Vec<T>
    where
        T: Clone,
        F: Fn(&HeaderMetadata) -> &Option<SymbolRef<Vec<SymbolRef<T>>>>,
    {
        self.get_metadata(f)
            .map(|v| v.iter().map(|s| s.value.clone()).collect())
            .unwrap_or_default()
    }

    pub fn lead_voice(&self) -> VoiceId {
        self.directives
            .voice
            .as_ref()
            .and_then(|directive| directive.lead)
            .map(|id| id.saturating_sub(1))
            .unwrap_or(0)
    }

    pub fn voice_selection(&self) -> VoiceSelection<'_> {
        VoiceSelection {
            include: self
                .directives
                .voice
                .as_ref()
                .and_then(|directive| directive.include.as_ref().map(|voices| voices.as_slice())),
        }
    }

    pub fn verse_selection(&self) -> VerseSelection<'_> {
        VerseSelection {
            count: self
                .get_metadata(|metadata| &metadata.verses)
                .copied()
                .unwrap_or_default(),
            include: self
                .directives
                .verses
                .as_ref()
                .map(|directive| directive.include.as_slice()),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct VoiceSelection<'a> {
    include: Option<&'a [usize]>,
}

impl VoiceSelection<'_> {
    pub fn includes(self, voice_id: VoiceId) -> bool {
        self.include
            .is_none_or(|include| include.contains(&(voice_id + 1)))
    }
}

#[derive(Debug, Clone, Copy)]
pub struct VerseSelection<'a> {
    count: usize,
    include: Option<&'a [usize]>,
}

impl VerseSelection<'_> {
    pub fn count(self) -> usize {
        self.count
    }

    pub fn includes(self, line: &LyricLineIr) -> bool {
        if line.kind.is_shared() {
            return self.include.is_none_or(|include| !include.is_empty());
        }

        line.verse
            .is_some_and(|verse| self.include.is_none_or(|include| include.contains(&verse)))
    }
}

#[derive(Debug, Default)]
pub struct HeaderMetadata {
    pub title: Field<String>,
    pub author: Field<List<String>>,
    pub composer: Field<List<String>>,
    pub arranger: Field<List<String>>,
    pub verses: Field<usize>,
    pub meter: Field<String>,
    pub description: Field<String>,
    pub release: Field<usize>,
    pub language: Field<String>,
    pub tags: Field<List<String>>,
}

impl FieldAssign for HeaderMetadata {
    fn assign_field(&mut self, data: AssignmentData, context: &mut Parser) {
        match data.key_name.as_str() {
            "title" => context.assign_field(data, &mut self.title),
            "author" => context.assign_field(data, &mut self.author),
            "composer" => context.assign_field(data, &mut self.composer),
            "arranger" => context.assign_field(data, &mut self.arranger),
            "verses" => context.assign_field(data, &mut self.verses),
            "meter" => context.assign_field(data, &mut self.meter),
            "description" => context.assign_field(data, &mut self.description),
            "release" => context.assign_field(data, &mut self.release),
            "language" => context.assign_field(data, &mut self.language),
            "tags" => context.assign_field(data, &mut self.tags),
            _ => {
                context.reporter.error(
                    data.full_range,
                    DiagnosticKind::UnknownField(data.key_name.clone()),
                );
            }
        }
    }
}
