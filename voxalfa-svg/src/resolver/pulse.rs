use std::collections::HashMap;

use voxalfa_core::{
    ast::solfa::PulseAccent,
    data_types::*,
    ir::{
        PulseView, SectionIr, SubSectionIr,
        lyrics::LyricLineIr,
        solfa::{NoteKind, PulseIr},
    },
    output::FinalOutput,
    validation::event::FLOAT_ERROR,
};

use crate::{
    locale::Locale,
    model::{
        BridgeTone, FlatMarker, FlatSpan, FlatVolta, LyricBlock, LyricToken, MarkerGlyph,
        MarkerKind, PulseNoteGroup, PulseNoteUnit, PulseStack, SpanKind, VoiceInstance,
    },
    resolver::{
        index::{IndexedNote, RelativeIndex, make_indexed_notes, resolve_index},
        label::{jump_label, key_label},
        lyrics::{SvgLyric, SvgLyricsOutput},
    },
};

pub struct PulseResolverOutput<'a> {
    pub pulses: Vec<PulseStack<'a>>,
    pub spans: Vec<FlatSpan>,
    pub lyrics: Vec<LyricBlock>,
}

pub struct PulseResolver<'a, 'd> {
    data: &'a FinalOutput,
    locale: &'d Locale,
    lyrics_map: HashMap<usize, SvgLyric>,
    pulses: Vec<PulseStack<'a>>,
    spans: Vec<FlatSpan>,
    lyrics: Vec<LyricBlock>,
    pending_markers: Vec<(usize, FlatMarker)>,
    pending_barlines: Vec<(usize, f32)>,
    pending_bridge_keys: Vec<(usize, Key)>,
    pending_bridge_tones: Vec<PendingBridgeTone>,
    subsection_keys: Vec<Option<Key>>,
    default_key: Option<Key>,
    current_time: TimeSignature,
    bridge_tone: bool,
    verses: usize,
}

struct PendingBridgeTone {
    pulse: usize,
    unit: f32,
    old_key: Key,
    new_key: Key,
    voices: Vec<VoiceInstance>,
}

struct SectionContext<'a> {
    id: usize,
    section: &'a SectionIr,
    start: usize,
    time: TimeSignature,
    time_changed: bool,
    notes: Vec<IndexedNote>,
    voices: Vec<Vec<VoiceInstance>>,
}

impl SectionContext<'_> {
    fn resolve_index(&self, target: f32, after: bool) -> Option<RelativeIndex> {
        let resolved = resolve_index(&self.notes, target, after)?;

        Some(RelativeIndex {
            pulse: self.start + resolved.pulse,
            unit: resolved.unit,
        })
    }
}

impl<'a, 'b> PulseResolver<'a, 'b> {
    pub fn new(
        data: &'a FinalOutput,
        locale: &'b Locale,
        lyrics: SvgLyricsOutput,
        default_time: TimeSignature,
    ) -> Self {
        let verses = data
            .header
            .get_metadata(|m| &m.verses)
            .copied()
            .unwrap_or_default();

        let default_key = data.header.get_params(|p| &p.key).copied();
        let key_directive = data.header.directives.key.as_ref();
        let bridge_tone = key_directive.and_then(|k| k.bridge_tone).unwrap_or(true);

        Self {
            data,
            verses,
            locale,
            lyrics_map: lyrics.lyrics_map,
            pulses: Vec::new(),
            spans: Vec::new(),
            lyrics: Vec::new(),
            pending_markers: Vec::new(),
            pending_barlines: Vec::new(),
            pending_bridge_keys: Vec::new(),
            pending_bridge_tones: Vec::new(),
            subsection_keys: Vec::new(),
            default_key,
            bridge_tone,
            current_time: default_time,
        }
    }

    pub fn resolve(mut self) -> PulseResolverOutput<'a> {
        for (section_id, section) in self.data.body.sections.iter().enumerate() {
            self.process_section(section_id, section);
        }

        for (pulse_id, marker) in self.pending_markers.drain(..) {
            if let Some(pulse) = self.pulses.get_mut(pulse_id) {
                pulse.markers.push(marker);
            }
        }

        for (pulse_id, index) in self.pending_barlines.drain(..) {
            if let Some(pulse) = self.pulses.get_mut(pulse_id) {
                pulse.section_break = Some(index);
            }
        }

        for index in 0..self.pulses.len() {
            let pulse = &self.pulses[index];
            let previous = index.checked_sub(1).map(|id| &self.pulses[id]);

            let double_bar = pulse.section_break == Some(0.0)
                || previous.is_some_and(|p| p.section_break == Some(1.0))
                || previous.is_some_and(|p| p.volta.is_some() && pulse.volta.is_some());

            self.pulses[index].double_bar = double_bar;
        }

        self.apply_bridge_tones();
        self.set_measure_boundary();

        PulseResolverOutput {
            pulses: self.pulses,
            spans: self.spans,
            lyrics: self.lyrics,
        }
    }

    fn process_section(&mut self, section_id: usize, section: &'a SectionIr) {
        let declared_time = section.params.time.as_ref().map(|time| time.value);
        let time_changed = declared_time.is_some_and(|time| time != self.current_time);
        let section_end = self.data.body.sections.len();
        let start = self.pulses.len();

        let root_views = self.iter_views(section_id, section_end, None);
        let voices = self.get_section_voices(section);
        let notes = make_indexed_notes(root_views);
        let volta = build_volta(section);

        if let Some(time) = declared_time {
            self.current_time = time;
        }

        let pulse_count = section
            .items
            .first()
            .map(|sub| sub.views.len())
            .unwrap_or(0);

        if pulse_count == 0 {
            return;
        }

        self.subsection_keys
            .resize(section.items.len(), self.default_key);

        let context = SectionContext {
            id: section_id,
            time: self.current_time,
            start,
            notes,
            voices,
            section,
            time_changed,
        };

        self.build_section_lyrics(&context);

        for pulse_id in 0..pulse_count {
            self.build_pulse(&context, pulse_id, volta.as_ref());
        }

        // order matters for rendering
        self.add_touch_markers(&context);
        self.add_dynamic_markers(&context);
        self.add_jump_markers(&context);
        self.add_label_markers(&context);
        self.add_bridge_markers(&context);
        self.add_time_marker(&context);
        self.add_key_markers(&context);
        self.add_tempo_markers(&context);
        self.add_tempo_spans(&context);
        self.add_barline_markers(&context);
        self.mark_ending(&context);
    }

    fn iter_views(
        &self,
        start: usize,
        end: usize,
        sub_id: Option<usize>,
    ) -> impl Iterator<Item = &PulseView> {
        self.data.body.sections[start..end]
            .iter()
            .flat_map(move |section| {
                section
                    .items
                    .get(sub_id.unwrap_or_default())
                    .map(|sub| &sub.views)
            })
            .flatten()
    }

    fn get_last_section_index(&self, section_id: usize) -> f32 {
        let views = self.iter_views(section_id, section_id + 1, None);
        let postitions = make_indexed_notes(views);

        postitions.last().map(|note| note.abs_index).unwrap_or(0.0)
    }

    fn get_section_voices(&self, section: &SectionIr) -> Vec<Vec<VoiceInstance>> {
        let mut voices = Vec::with_capacity(section.items.len());
        let selection = self.data.header.voice_selection();

        for sub in &section.items {
            let mut subsection = Vec::with_capacity(sub.solfa.len());

            for line in &sub.solfa {
                let mut first = None;
                let mut voice_ids = Vec::new();

                for voice in &line.voices {
                    if selection.includes(voice.voice_id) {
                        if first.is_none() {
                            first = Some((voice.voice_id, voice.role));
                        }

                        voice_ids.push(voice.voice_id);
                    }
                }

                if let Some((id, role)) = first {
                    subsection.push(VoiceInstance {
                        id,
                        role,
                        grouped: line.unison,
                        voice_ids,
                    });
                }
            }

            voices.push(subsection);
        }

        voices
    }

    fn build_section_lyrics(&mut self, context: &SectionContext) {
        let verse_selection = self.data.header.verse_selection();

        for (sub_id, sub) in context.section.items.iter().enumerate() {
            let mut verses = Vec::new();

            for line in sub.lyrics.iter().take(self.verses) {
                if verse_selection.includes(line) {
                    let lyrics = self.build_lyrics_line(&sub.views, line, context.start);

                    verses.push(lyrics);
                }

                if line.kind.is_shared() {
                    break;
                }
            }

            self.lyrics.push(LyricBlock {
                voices: context.voices[sub_id].clone(),
                verses,
            });
        }
    }

    fn build_lyrics_line(
        &self,
        views: &[PulseView],
        line: &LyricLineIr,
        section_start: usize,
    ) -> Vec<LyricToken> {
        let mut tokens = Vec::new();

        if views.is_empty() {
            return tokens;
        }

        let mut pulse = 0;
        let mut slot = 0;

        for (index, column) in line.columns.iter().enumerate() {
            if pulse >= views.len() {
                break;
            }

            let start_pulse = pulse;
            let start_unit = slot_unit(&views[pulse], slot);

            let mut remaining = column.span;

            while remaining > 0 && pulse < views.len() {
                let slot_count = views[pulse].durations.len();

                if slot >= slot_count {
                    pulse += 1;
                    slot = 0;
                    continue;
                }

                let available = slot_count - slot;
                let step = remaining.min(available);

                remaining -= step;
                slot += step;

                if slot >= slot_count {
                    pulse += 1;
                    slot = 0;
                }
            }

            let (end_pulse, end_unit) = if pulse >= views.len() {
                (views.len() - 1, 1.0)
            } else {
                (pulse, slot_unit(&views[pulse], slot))
            };

            let Some(lyric) = self.lyrics_map.get(&column.sid) else {
                continue;
            };

            tokens.push(LyricToken {
                start_pulse: section_start + start_pulse,
                start_unit,
                end_pulse: section_start + end_pulse,
                end_unit,
                text: lyric.content.clone(),
                width: lyric.width,
                operator: line.operators.get(index).map(|operator| operator.value),
                underlines: lyric.underlines.clone(),
            });
        }

        tokens
    }

    fn set_measure_boundary(&mut self) {
        let mut start = 0;

        while start < self.pulses.len() {
            let time = self.pulses[start].time;
            let mut end = start;

            while end < self.pulses.len() && self.pulses[end].time == time {
                end += 1;
            }

            let top = time.top as usize;

            let offset = (start..end)
                .find(|&index| self.pulses[index].accent == PulseAccent::Strong)
                .map(|index| index - start)
                .unwrap_or(0);

            for index in start..end {
                let relative = index - start;

                if relative >= offset && (relative - offset).is_multiple_of(top) {
                    self.pulses[index].measure_start = true
                }
            }

            start = end;
        }
    }

    fn add_time_marker(&mut self, context: &SectionContext) {
        let section = context.section;

        if context.time_changed
            && let Some(time) = section.params.time.as_ref().map(|time| time.value)
        {
            self.pending_markers.push((
                context.start,
                FlatMarker {
                    kind: MarkerKind::TimeSignature,
                    glyph: MarkerGlyph::Text(format!("{}/{}", time.top, time.bottom)),
                    unit: 0.0,
                    voice: None,
                },
            ));
        }
    }

    fn add_key_markers(&mut self, context: &SectionContext) {
        let Some(keys) = &context.section.params.key else {
            return;
        };

        let section_end = self.data.body.sections.len();
        let mut subsection_notes = Vec::new();

        if self.bridge_tone {
            for sub_id in 0..context.section.items.len() {
                let views = self.iter_views(context.id, section_end, Some(sub_id));
                subsection_notes.push(make_indexed_notes(views));
            }
        }

        for key in &keys.value {
            let key = &key.value;
            let index = if key.implicit { 0.0 } else { key.start };
            let new_key = key.value;

            if let Some(index) = context.resolve_index(index, false) {
                let bridge = self
                    .pending_bridge_keys
                    .iter()
                    .position(|(pulse, value)| *pulse + 1 == index.pulse && *value == new_key);

                if let Some(bridge) = bridge {
                    self.pending_bridge_keys.remove(bridge);
                } else {
                    self.pending_markers
                        .push((index.pulse, self.key_marker(new_key, index.unit)));
                }
            }

            if self.bridge_tone {
                for (sub_id, positions) in subsection_notes.iter().enumerate() {
                    let Some(resolved) = resolve_index(positions, index, false) else {
                        continue;
                    };

                    let old_key = self.subsection_keys[sub_id].or(self.default_key);

                    if let Some(old_key) = old_key
                        && old_key != new_key
                    {
                        self.pending_bridge_tones.push(PendingBridgeTone {
                            pulse: context.start + resolved.pulse,
                            unit: resolved.unit,
                            old_key,
                            new_key,
                            voices: context.voices[sub_id].clone(),
                        });
                    }

                    self.subsection_keys[sub_id] = Some(new_key);
                }
            }

            self.default_key = Some(new_key);
        }
    }

    fn add_tempo_markers(&mut self, context: &SectionContext) {
        let Some(tempos) = &context.section.params.tempo else {
            return;
        };

        for tempo in &tempos.value {
            let timed = &tempo.value;
            let tempo = &timed.value;
            let index = if timed.implicit { 0.0 } else { timed.start };

            if let Some(index) = context.resolve_index(index, false) {
                let tempo_styles = &self.data.header.directives.tempo;

                let (kind, label) = match tempo {
                    ExtendedTempo::Progressive(_) => continue,
                    ExtendedTempo::Static(bpm) => {
                        if let Some(alias) = tempo_styles.iter().find(|t| t.value == *bpm) {
                            let style = alias.style.clone();
                            (MarkerKind::Tempo { style }, alias.text.clone())
                        } else {
                            (MarkerKind::Bpm, format!("M. {bpm}."))
                        }
                    }
                };

                self.pending_markers.push((
                    index.pulse,
                    FlatMarker {
                        kind,
                        glyph: MarkerGlyph::Text(label),
                        unit: index.unit,
                        voice: None,
                    },
                ));
            }
        }
    }

    fn add_bridge_markers(&mut self, context: &SectionContext) {
        let section_end = self.data.body.sections.len();

        for (sub_id, sub_section) in context.section.items.iter().enumerate() {
            let Some(bridges) = &sub_section.params.bridge else {
                continue;
            };

            let views = self.iter_views(context.id, section_end, Some(sub_id));
            let positions = make_indexed_notes(views);

            for timed in &bridges.value {
                let event = &timed.value;
                let index = if event.implicit { 0.0 } else { event.start };

                let Some(resolved) = resolve_index(&positions, index, false) else {
                    continue;
                };

                let key = event.value;
                let pulse = context.start + resolved.pulse;

                if self.bridge_tone {
                    let old_key = self.subsection_keys[sub_id].or(self.default_key);

                    if let Some(old_key) = old_key
                        && old_key != key
                    {
                        self.pending_bridge_tones.push(PendingBridgeTone {
                            pulse,
                            unit: resolved.unit,
                            old_key,
                            new_key: key,
                            voices: context.voices[sub_id].clone(),
                        });
                    }

                    self.subsection_keys[sub_id] = Some(key);
                }

                self.pending_bridge_keys.push((pulse, key));
                self.pending_markers
                    .push((pulse, self.key_marker(key, resolved.unit)));
            }
        }
    }

    fn add_label_markers(&mut self, context: &SectionContext) {
        for label in &context.section.directives.labels {
            let Some(index) = context.resolve_index(label.index, false) else {
                continue;
            };

            self.pending_markers.push((
                index.pulse,
                FlatMarker {
                    kind: MarkerKind::Label {
                        style: label.style.clone(),
                        align: label.align,
                    },
                    glyph: MarkerGlyph::Text(label.text.clone()),
                    unit: index.unit,
                    voice: None,
                },
            ));
        }
    }

    fn key_marker(&self, key: Key, unit: f32) -> FlatMarker {
        let key_style = self.data.header.directives.key.as_ref();
        let default_prefix = self.locale.key_prefix();

        let custom_prefix = key_style
            .and_then(|key| key.prefix.as_deref())
            .map(|prefix| prefix.trim());

        let prefix = match custom_prefix {
            Some(prefix) if !prefix.is_empty() => prefix,
            _ => default_prefix,
        };

        let style = key_style.and_then(|key| key.label_style.clone());
        let label = key_label(key);
        let text = format!("{prefix} {label}");

        FlatMarker {
            kind: MarkerKind::Key { style },
            glyph: MarkerGlyph::Text(text),
            unit,
            voice: None,
        }
    }

    fn add_dynamic_markers(&mut self, context: &SectionContext) {
        for (sub_id, sub) in context.section.items.iter().enumerate() {
            let voice = context.voices[sub_id].first().cloned();

            self.add_dynamic_markers_impl(context, sub_id, sub, voice);
        }
    }

    fn add_dynamic_markers_impl(
        &mut self,
        context: &SectionContext,
        sub_id: usize,
        sub_section: &SubSectionIr,
        voice: Option<VoiceInstance>,
    ) {
        let Some(dynamics) = &sub_section.params.dynamics else {
            return;
        };

        let offset = context.start;
        let section_end = self.data.body.sections.len();
        let views = self.iter_views(context.id, section_end, Some(sub_id));
        let positions = make_indexed_notes(views);

        for timed in &dynamics.value {
            let event = &timed.value;
            let dynamic = event.value;

            let span_kind = match dynamic {
                Dynamic::Cresc => Some(SpanKind::Cresc),
                Dynamic::Decresc => Some(SpanKind::Decresc),
                Dynamic::Dim => Some(SpanKind::Dim),
                _ => None,
            };

            if let Some(kind) = span_kind {
                let Some(start) = resolve_index(&positions, event.start, false) else {
                    continue;
                };

                let Some(end) = event.end.and_then(|e| resolve_index(&positions, e, false)) else {
                    continue;
                };

                self.spans.push(FlatSpan {
                    kind,
                    voice: voice.clone(),
                    start_pulse: offset + start.pulse,
                    start_unit: start.unit,
                    end_pulse: offset + end.pulse,
                    end_unit: end.unit,
                });
            } else if let Some(resolved) = resolve_index(&positions, event.start, false) {
                let marker = FlatMarker {
                    kind: MarkerKind::Dynamic,
                    glyph: MarkerGlyph::Text(dynamic.to_string()),
                    unit: resolved.unit,
                    voice: voice.clone(),
                };

                self.pending_markers.push((offset + resolved.pulse, marker));
            };
        }
    }

    fn add_tempo_spans(&mut self, context: &SectionContext) {
        let Some(tempos) = &context.section.params.tempo else {
            return;
        };

        let last_index = self.get_last_section_index(context.id);

        for tempo in &tempos.value {
            let timed = &tempo.value;

            let ExtendedTempo::Progressive(kind) = timed.value else {
                continue;
            };

            let start_index = if timed.implicit { 0.0 } else { timed.start };

            let end_index = if timed.implicit {
                last_index
            } else {
                timed.end.unwrap_or_default()
            };

            let Some(start) = context.resolve_index(start_index, false) else {
                continue;
            };
            let Some(end) = context.resolve_index(end_index, false) else {
                continue;
            };

            self.spans.push(FlatSpan {
                kind: SpanKind::Progressive(kind),
                voice: None,
                start_pulse: start.pulse,
                start_unit: start.unit,
                end_pulse: end.pulse,
                end_unit: end.unit,
            });
        }
    }

    fn add_jump_markers(&mut self, context: &SectionContext) {
        let last_index = self.get_last_section_index(context.id);

        if let Some(jumps) = &context.section.params.jump {
            for jump in &jumps.value {
                let jump = &jump.value;

                let index = if jump.implicit {
                    last_index
                } else {
                    jump.start
                };

                if let Some(index) = context.resolve_index(index, true) {
                    let label = jump_label(jump.value, context.section.get_repeat());

                    self.pending_markers.push((
                        index.pulse,
                        FlatMarker {
                            kind: MarkerKind::Jump,
                            glyph: MarkerGlyph::Text(label),
                            unit: index.unit,
                            voice: None,
                        },
                    ));
                }
            }
        }

        if let Some(marks) = &context.section.params.mark {
            for mark in &marks.value {
                let mark = &mark.value;
                let after = mark.value.is_after();

                let glyph = match mark.value {
                    Mark::Segno(index) => MarkerGlyph::Segno(index),
                    Mark::Coda => MarkerGlyph::Text("Coda".to_string()),
                    Mark::ToCoda => MarkerGlyph::Text("To Coda".to_string()),
                    Mark::Fine => MarkerGlyph::Text("Fine".to_string()),
                };

                let index = if mark.implicit {
                    if after { last_index } else { 0.0 }
                } else {
                    mark.start
                };

                if let Some(index) = context.resolve_index(index, after) {
                    self.pending_markers.push((
                        index.pulse,
                        FlatMarker {
                            kind: MarkerKind::Mark,
                            glyph,
                            unit: index.unit,
                            voice: None,
                        },
                    ));
                }
            }
        }
    }

    fn add_barline_markers(&mut self, context: &SectionContext) {
        let Some(barlines) = &context.section.params.barline else {
            return;
        };

        let last_index = self.get_last_section_index(context.id);

        for barline in &barlines.value {
            let timed = &barline.value;

            let index = if timed.implicit {
                last_index
            } else {
                timed.start
            };

            if let Some(index) = context.resolve_index(index, true)
                && matches!(timed.value, Barline::Double)
            {
                self.pending_barlines.push((index.pulse, index.unit));
            }
        }
    }

    fn mark_ending(&mut self, context: &SectionContext) {
        let is_last = self.data.body.sections.len() == context.id + 1;

        if is_last && let Some(pulse) = self.pulses.last_mut() {
            pulse.section_break = Some(1.0);
        }
    }

    fn add_touch_markers(&mut self, context: &SectionContext) {
        let Some(touches) = &context.section.params.touches else {
            return;
        };

        for timed in &touches.value {
            let event = &timed.value;

            if let Some(index) = context.resolve_index(event.start, false) {
                self.pending_markers.push((
                    index.pulse,
                    FlatMarker {
                        kind: MarkerKind::Touch,
                        glyph: MarkerGlyph::Touch(event.value),
                        unit: index.unit,
                        voice: None,
                    },
                ));
            };
        }
    }

    fn build_pulse(
        &mut self,
        context: &SectionContext<'a>,
        pulse_id: usize,
        volta: Option<&FlatVolta>,
    ) {
        let mut stack = Vec::new();
        let mut accent = PulseAccent::Strong;

        for (sub_id, sub) in context.section.items.iter().enumerate() {
            let mut group = Vec::new();

            for voice in &context.voices[sub_id] {
                let pulse = sub
                    .solfa
                    .iter()
                    .find_map(|s| s.has_voice(voice.id).then_some(&s.pulses[pulse_id]));

                if let Some(pulse) = pulse {
                    group.push(PulseNoteUnit {
                        voice: voice.clone(),
                        pulse,
                    });
                }
            }

            if let Some(unit) = group.first() {
                accent = unit.pulse.accent;
            }

            if !group.is_empty() {
                stack.push(PulseNoteGroup { rows: group });
            }
        }

        let pulse = PulseStack {
            accent,
            time: context.time,
            section_id: context.id,
            measure_start: false,
            section_break: None,
            double_bar: false,
            markers: Vec::new(),
            volta: volta.cloned(),
            groups: stack,
            bridge_tones: Vec::new(),
        };

        self.pulses.push(pulse);
    }

    fn apply_bridge_tones(&mut self) {
        let spelling = self.locale.raised_spelling();

        for event in std::mem::take(&mut self.pending_bridge_tones) {
            let Some(pulse) = self.pulses.get(event.pulse) else {
                continue;
            };

            let mut tones = Vec::new();

            for group in &pulse.groups {
                for unit in &group.rows {
                    if !event
                        .voices
                        .iter()
                        .any(|current| current.id == unit.voice.id)
                    {
                        continue;
                    }

                    let Some(step) = column_at_unit(unit.pulse, event.unit) else {
                        continue;
                    };

                    let NoteKind::Note(note) = &unit.pulse.columns[step].note else {
                        continue;
                    };

                    let transposed = note.transpose(event.old_key, event.new_key, spelling);

                    tones.push(BridgeTone {
                        voice: unit.voice.id,
                        step,
                        text: transposed.text(),
                        octave: transposed.octave,
                    });
                }
            }

            self.pulses[event.pulse].bridge_tones.extend(tones);
        }
    }
}

fn column_at_unit(pulse: &PulseIr, unit: f32) -> Option<usize> {
    let mut clock = 0u32;

    for (step, column) in pulse.columns.iter().enumerate() {
        let start = clock as f32 / pulse.factor as f32;

        if (start - unit).abs() < FLOAT_ERROR {
            return Some(step);
        }

        clock += column.duration as u32;
    }

    None
}

fn build_volta(section: &SectionIr) -> Option<FlatVolta> {
    section.params.ending.as_ref().map(|ending| FlatVolta {
        number: ending.value,
    })
}

fn slot_unit(view: &PulseView, slot: usize) -> f32 {
    let total: u32 = view.durations.iter().map(|&duration| duration as u32).sum();

    let elapsed: u32 = view
        .durations
        .iter()
        .take(slot)
        .map(|&duration| duration as u32)
        .sum();

    elapsed as f32 / total as f32
}
