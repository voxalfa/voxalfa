use crate::{
    ast::{
        body::Section,
        lyrics::LyricToken,
        parser::ParserOutput,
        solfa::{LineVoice, Pulse, PulseAccent},
        symbols::{SymbolRef, VoiceId},
    },
    data_types::{List, TimeSignature, Voice, is_valid_meter},
    diagnostics::{
        reporter::DiagnosticReporter,
        types::{DiagnosticKind, ReportStage},
    },
    ts_utils::range::RangeUtil,
};
use std::collections::BTreeMap;

#[derive(Debug)]
pub struct DocumentValidatorOutput {
    pub reporter: DiagnosticReporter,
}

#[derive(Debug)]
pub struct DocumentValidator<'a> {
    output: &'a ParserOutput,
    reporter: DiagnosticReporter,
}

impl<'a> DocumentValidator<'a> {
    pub fn new(output: &'a ParserOutput) -> Self {
        Self {
            output,
            reporter: DiagnosticReporter::new(ReportStage::Validation),
        }
    }

    pub fn validate(mut self) -> DocumentValidatorOutput {
        self.validate_meter();
        self.validate_pulses();
        self.validate_voice_def();
        self.validate_voices();
        self.validate_time_signature();
        self.validate_lyrics_join();

        DocumentValidatorOutput {
            reporter: self.reporter,
        }
    }

    fn validate_meter(&mut self) {
        let Some(meter) = self.output.header.metadata.meter.as_ref() else {
            return;
        };

        if is_valid_meter(&meter.value) {
            return;
        }

        let range = self.output.symbols.get_symbol_range(meter.sid);

        self.reporter
            .error(range, DiagnosticKind::InvalidMeter(meter.value.clone()));
    }

    fn validate_pulses(&mut self) {
        for section in &self.output.body.sections {
            let solfa = section
                .items
                .iter()
                .flat_map(|s| &s.solfa)
                .collect::<Vec<_>>();

            let reference = solfa.iter().max_by_key(|s| s.pulses.len());

            for line in solfa.iter() {
                let Some(reference) = reference else { continue };

                let current_len = line.pulses.len();
                let reference_len = reference.pulses.len();

                if current_len != reference_len {
                    let range = self.output.symbols.get_scope_range(line.sid);
                    let context_range = self.output.symbols.get_scope_range(reference.sid);

                    self.reporter.error(
                        range,
                        DiagnosticKind::PulseCountMismatch(
                            reference_len,
                            current_len,
                            context_range,
                        ),
                    );
                }
            }
        }
    }

    fn validate_voice_def(&mut self) {
        if self.output.header.get_params(|p| &p.voices).is_some() {
            return;
        }

        let output = self.output;
        let context_range = output.symbols.get_scope_range(output.header.sid);

        for section in &output.body.sections {
            let has_solfa = section.items.iter().any(|sub| !sub.solfa.is_empty());

            if has_solfa || section.params.voices.is_some() {
                let range = output.symbols.get_scope_range(section.sid);

                self.reporter.error(
                    range,
                    DiagnosticKind::UndefinedVoiceParameter(context_range),
                );
            }
        }
    }

    fn validate_voices(&mut self) {
        let output = self.output;

        let Some(voices_def) = &output.header.params.voices else {
            return;
        };

        let expected_voices = &voices_def.value;
        let expected_count = expected_voices.len();
        let header_voices = (0..expected_count).collect::<Vec<_>>();
        let mut selected = header_voices.clone();

        for section in &output.body.sections {
            if let Some(selection) = &section.params.voices {
                self.validate_voice_refs(&selection.value, &header_voices, voices_def);

                if let Some(resolved) = section.params.resolve_voices() {
                    selected = resolved;
                }
            }

            self.validate_section_voices(section, &selected, voices_def);
        }
    }

    fn validate_section_voices(
        &mut self,
        section: &Section,
        selected: &[VoiceId],
        voices_def: &SymbolRef<List<Voice>>,
    ) {
        let expected_voices = &voices_def.value;
        let context_range = self.output.symbols.get_symbol_range(voices_def.sid);
        let mut remaining = selected;

        let lines = section.items.iter().flat_map(|sub_section| {
            sub_section
                .solfa
                .iter()
                .map(|line| (line, sub_section.params.unison.as_ref()))
        });

        for (line, group) in lines {
            let range = self.output.symbols.get_symbol_range(line.voice.sid);

            match line.voice.value {
                LineVoice::Single(voice)
                    if let Some((&voice_id, rest)) = remaining.split_first() =>
                {
                    remaining = rest;

                    if let Some(expected) = expected_voices.get(voice_id)
                        && voice != expected.value
                    {
                        self.reporter
                            .error(range, DiagnosticKind::VoiceMismatch(expected.value, voice));
                    }
                }
                LineVoice::Single(voice) => {
                    self.reporter
                        .error(range, DiagnosticKind::UndefinedVoice(voice, context_range));
                }
                LineVoice::Group if let Some(group) = group => {
                    let group_valid = self.validate_voice_refs(&group.value, selected, voices_def);
                    let expected = group.value.iter().map(|item| item.value.saturating_sub(1));

                    let entries_match = remaining
                        .get(..group.value.len())
                        .is_some_and(|slice| slice.iter().copied().eq(expected));

                    if group_valid && !entries_match {
                        let group_range = self.output.symbols.get_symbol_range(group.sid);

                        self.reporter
                            .error(group_range, DiagnosticKind::UnisonMismatch);
                    }

                    remaining = remaining.get(group.value.len()..).unwrap_or_default();
                }
                LineVoice::Group => {
                    if remaining.is_empty() {
                        self.reporter.error(range, DiagnosticKind::EmptyVoices);
                    }

                    remaining = &[];
                }
            }
        }

        let count = selected.len() - remaining.len();

        if count > 0 && count != selected.len() {
            let range = self.output.symbols.get_scope_range(section.sid);

            self.reporter.error(
                range,
                DiagnosticKind::VoiceCountMismatch(selected.len(), count, context_range),
            );
        }
    }

    fn validate_voice_refs(
        &mut self,
        selection: &[SymbolRef<usize>],
        selected: &[VoiceId],
        voices_def: &SymbolRef<List<Voice>>,
    ) -> bool {
        let expected_count = voices_def.value.len();
        let context_range = self.output.symbols.get_symbol_range(voices_def.sid);
        let mut previous = None;

        for item in selection {
            let index = item.value;
            let voice_id = index - 1;
            let range = self.output.symbols.get_symbol_range(item.sid);

            if let Some(previous) = previous.filter(|&p| index <= p) {
                self.reporter.error(
                    range,
                    DiagnosticKind::UnorderedVoiceIndices(index, previous),
                );

                return false;
            }

            if index == 0 || index > expected_count {
                self.reporter.error(
                    range,
                    DiagnosticKind::InvalidVoiceReference(index, expected_count, context_range),
                );

                return false;
            }

            if !selected.contains(&voice_id) {
                self.reporter
                    .error(range, DiagnosticKind::UnselectedVoice(index));

                return false;
            }

            previous = Some(index);
        }

        true
    }

    fn validate_time_signature(&mut self) {
        let sections = &self.output.body.sections;

        if let Some(time) = &self.output.header.params.time {
            let mut groups = vec![(time, Vec::new())];
            let mut selected = Vec::new();

            for section in sections {
                if let Some(time) = &section.params.time {
                    groups.push((time, Vec::new()));
                }

                if let Some(resolved) = section.params.resolve_voices() {
                    selected = resolved;
                }

                let last_index = groups.len() - 1;

                groups[last_index].1.push((section, selected.clone()));
            }

            for (time, sections) in groups {
                let mut voice_lines: BTreeMap<_, Vec<&Pulse>> = BTreeMap::new();

                for (section, selected) in sections {
                    let voices = section.resolve_voices(&selected);
                    let lines = section.items.iter().flat_map(|item| &item.solfa);

                    for (line, voice_ids) in lines.zip(voices) {
                        for voice_id in voice_ids {
                            voice_lines
                                .entry(voice_id)
                                .or_default()
                                .extend(&line.pulses);
                        }
                    }
                }

                for lines in voice_lines.values() {
                    self.validate_linear_voice(lines, time);
                }
            }
        } else {
            let solfa_lines = sections
                .iter()
                .flat_map(|section| &section.items)
                .flat_map(|sub| &sub.solfa);

            for line in solfa_lines {
                let range = self.output.symbols.get_scope_range(line.sid);
                let context_range = self.output.symbols.get_scope_range(self.output.header.sid);

                self.reporter
                    .error(range, DiagnosticKind::UndefinedTimeParameter(context_range));
            }
        }
    }

    fn validate_linear_voice(&mut self, pulses: &[&Pulse], time: &SymbolRef<TimeSignature>) {
        let start_offset = pulses
            .iter()
            .position(|p| p.accent.value == PulseAccent::Strong)
            .unwrap_or_default();

        let top = time.value.top as usize;
        let check_accent = pulses.len() >= top;
        let mut last_is_note = false;

        for (pulse_id, pulse) in pulses.iter().enumerate() {
            if pulse.tokens.is_empty() {
                last_is_note = false;
            }

            for (index, token) in pulse.tokens.iter().enumerate() {
                if token.value.is_prolongation() && !last_is_note {
                    let range = self.output.symbols.get_symbol_range(token.sid);

                    self.reporter
                        .error(range, DiagnosticKind::InvalidNoteProlongation);
                }

                if (index == 0 || index == pulse.tokens.len() - 1) && token.value.is_beat_divider()
                {
                    last_is_note = false;
                }

                if token.value.is_note() {
                    last_is_note = true;
                }
            }

            if !check_accent {
                continue;
            }

            let position = (pulse_id + top - (start_offset % top)) % top;
            let expected = time.value.get_accent(position);

            if pulse.accent.value != expected {
                let range = self.output.symbols.get_symbol_range(pulse.accent.sid);
                let context_range = self.output.symbols.get_symbol_range(time.sid);

                self.reporter.error(
                    range,
                    DiagnosticKind::MismatchedPulseAccent(
                        expected,
                        pulse.accent.value,
                        context_range,
                    ),
                );
            }
        }
    }

    fn validate_lyrics_join(&mut self) {
        let sections = &self.output.body.sections;

        for (id, section) in sections.iter().enumerate() {
            if let Some(next_section) = sections.get(id + 1) {
                if section.params.ending.is_some() {
                    continue;
                }

                for line in section.items.iter().flat_map(|s| &s.lyrics) {
                    if line.anchor.is_none() {
                        let range = self.output.symbols.get_scope_range(line.sid);
                        let context_range = self.output.symbols.get_scope_range(next_section.sid);

                        self.reporter.error(
                            range.end(),
                            DiagnosticKind::ExpectedLyricJoin(context_range),
                        );
                    }
                }
            } else {
                for line in section.items.iter().flat_map(|s| &s.lyrics) {
                    if let Some((anchor_range, LyricToken::Operator(op))) =
                        line.anchor.zip(line.tokens.last())
                    {
                        let operator_range = self.output.symbols.get_symbol_range(op.sid);
                        let range = operator_range.merge(anchor_range);
                        let context_range = self.output.symbols.get_scope_range(section.sid);

                        self.reporter
                            .error(range, DiagnosticKind::UnusedLyricJoin(context_range.end()));
                    }
                }
            }
        }
    }
}
