use crate::{
    ast::{
        parser::Parser,
        symbols::{Field, FieldAssign, VoiceId},
    },
    data_types::{
        Barline, Dynamic, ExtendedTempo, Jump, Key, List, Mark, TimeSignature, TimedList, Touch,
        Voice,
    },
    diagnostics::types::DiagnosticKind,
    ts_utils::{range::RangeUtil, types::AssignmentData},
};

#[derive(Debug, Default)]
pub struct InitialParams {
    pub key: Field<Key>,
    pub time: Field<TimeSignature>,
    pub tempo: Field<f32>,
    pub voices: Field<List<Voice>>,
}

impl FieldAssign for InitialParams {
    fn assign_field(&mut self, data: AssignmentData, context: &mut Parser) {
        match data.key_name.as_str() {
            "key" => context.assign_field(data, &mut self.key),
            "time" => context.assign_field(data, &mut self.time),
            "tempo" => context.assign_field(data, &mut self.tempo),
            "voices" => context.assign_field(data, &mut self.voices),
            _ => {
                context.reporter.error(
                    data.full_range,
                    DiagnosticKind::UnknownParameter(data.key_name.clone()),
                );
            }
        }

        if let Some(voices) = &self.voices {
            context.tree.define_voices(&voices.value);
        }
    }
}

#[derive(Debug, Default, Clone)]
pub struct SectionParams {
    pub time: Field<TimeSignature>,
    pub voices: Field<List<usize>>,
    pub tempo: Field<TimedList<ExtendedTempo>>,
    pub ending: Field<usize>,
    pub key: Field<TimedList<Key>>,
    pub jump: Field<TimedList<Jump>>,
    pub mark: Field<TimedList<Mark>>,
    pub touches: Field<TimedList<Touch>>,
    pub barline: Field<TimedList<Barline>>,
    pub repeat: Field<usize>,
}

impl SectionParams {
    pub fn has_events(&self) -> bool {
        self.tempo.is_some()
            || self.time.is_some()
            || self.key.is_some()
            || self.jump.is_some()
            || self.mark.is_some()
            || self.ending.is_some()
    }

    pub fn resolve_voices(&self) -> Option<Vec<VoiceId>> {
        let selection = self.voices.as_ref()?;

        Some(
            selection
                .value
                .iter()
                .map(|item| item.value.saturating_sub(1))
                .collect(),
        )
    }
}

impl FieldAssign for SectionParams {
    fn assign_field(&mut self, data: AssignmentData, context: &mut Parser) {
        match data.key_name.as_str() {
            "key" => context.assign_field(data, &mut self.key),
            "time" => context.assign_field(data, &mut self.time),
            "voices" => context.assign_field(data, &mut self.voices),
            "tempo" => context.assign_field(data, &mut self.tempo),
            "ending" => context.assign_field(data, &mut self.ending),
            "jump" => context.assign_field(data, &mut self.jump),
            "mark" => context.assign_field(data, &mut self.mark),
            "touches" => context.assign_field(data, &mut self.touches),
            "barline" => context.assign_field(data, &mut self.barline),
            "repeat" => context.assign_field(data, &mut self.repeat),
            "bridge" | "dynamics" | "unison" => {}
            _ => {
                context.reporter.error(
                    data.full_range,
                    DiagnosticKind::UnknownParameter(data.key_name.clone()),
                );
            }
        }
    }
}

#[derive(Debug, Default)]
pub struct SubSectionParams {
    pub bridge: Field<TimedList<Key>>,
    pub dynamics: Field<TimedList<Dynamic>>,
    pub unison: Field<List<usize>>,
}

impl FieldAssign for SubSectionParams {
    fn assign_field(&mut self, data: AssignmentData, context: &mut Parser) {
        match data.key_name.as_str() {
            "unison" => context.assign_field(data, &mut self.unison),
            "bridge" => context.assign_field(data, &mut self.bridge),
            "dynamics" => context.assign_field(data, &mut self.dynamics),
            _ => {
                let sub_sid = context
                    .tree
                    .get_scope(data.scope_id)
                    .parent
                    .and_then(|sid| context.tree.get_scope(sid).parent);

                let Some(sub_sid) = sub_sid else { return };
                let sub_section_scope = context.tree.get_scope(sub_sid);

                if sub_section_scope.local_id > 0
                    && let Some(parent_sid) = sub_section_scope.parent
                {
                    let context_range = context.tree.get_scope_range(parent_sid).start();

                    context.reporter.error(
                        data.full_range,
                        DiagnosticKind::NonTopLevelSectionParams(context_range),
                    );
                }
            }
        }
    }
}
