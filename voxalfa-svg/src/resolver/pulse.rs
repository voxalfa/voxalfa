use voxalfa_core::{
    ast::{lyrics::LyricOperatorKind, solfa::PulseAccent},
    data_types::*,
    ir::{PulseView, SectionIr, SubSectionIr, lyrics::LyricLineIr},
    output::{FinalOutput, lyrics::LyricsMap},
};

use crate::{
    locale::Locale,
    model::{
        FlatMarker, FlatSpan, FlatVolta, LyricToken, MarkerGlyph, MarkerKind, PulseStack,
        PulseStackItem, SectionLyrics, ShiftedLyrics, SpanKind, VoiceInstance,
    },
    resolver::{
        index::{IndexedNote, RelativeIndex, make_indexed_notes, resolve_index},
        label::{jump_label, key_label},
    },
};

pub struct PulseResolverOutput<'a> {
    pub pulses: Vec<PulseStack<'a>>,
    pub spans: Vec<FlatSpan>,
    pub verses: usize,
}

pub struct PulseResolver<'a, 'd> {
    data: &'a FinalOutput,
    locale: &'d Locale,
    lyrics_map: LyricsMap<f32>,
    pulses: Vec<PulseStack<'a>>,
    spans: Vec<FlatSpan>,
    pending_markers: Vec<(usize, FlatMarker)>,
    pending_barlines: Vec<(usize, f32)>,
    current_time: TimeSignature,
    verses: usize,
}

struct SectionContext<'a> {
    id: usize,
    section: &'a SectionIr,
    start: usize,
    time: TimeSignature,
    time_changed: bool,
    volta: Option<FlatVolta>,
    notes: Vec<IndexedNote>,
    lyrics: Vec<Vec<SectionLyrics>>,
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
        lyrics_map: LyricsMap<f32>,
        default_time: TimeSignature,
    ) -> Self {
        let verses = data
            .header
            .get_metadata(|m| &m.verses)
            .copied()
            .unwrap_or_default();

        Self {
            data,
            verses,
            locale,
            lyrics_map,
            pulses: Vec::new(),
            spans: Vec::new(),
            pending_markers: Vec::new(),
            pending_barlines: Vec::new(),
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

        self.set_measure_boundary();

        PulseResolverOutput {
            pulses: self.pulses,
            spans: self.spans,
            verses: self.verses,
        }
    }

    fn process_section(&mut self, section_id: usize, section: &'a SectionIr) {
        let declared_time = section.params.time.as_ref().map(|time| time.value);
        let time_changed = declared_time.is_some_and(|time| time != self.current_time);
        let section_end = self.data.body.sections.len();

        let lyrics = self.build_section_lyrics(section);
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

        let context = SectionContext {
            id: section_id,
            start: self.pulses.len(),
            time: self.current_time,
            volta,
            notes,
            lyrics,
            voices,
            section,
            time_changed,
        };

        for pulse_id in 0..pulse_count {
            let pulse = build_pulse(&context, pulse_id);
            self.pulses.push(pulse);
        }

        self.add_start_markers(&context);
        self.add_dynamic_markers(&context);
        self.add_tempo_spans(&context);
        self.add_touch_markers(&context);
        self.add_jump_markers(&context);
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
        let mut id = 0;

        for sub in &section.items {
            let mut subsection = Vec::with_capacity(sub.solfa.len());

            for line in &sub.solfa {
                subsection.push(VoiceInstance {
                    id,
                    role: line.voice,
                });

                id += 1;
            }

            voices.push(subsection);
        }

        voices
    }

    fn build_section_lyrics(&self, section: &SectionIr) -> Vec<Vec<SectionLyrics>> {
        section
            .items
            .iter()
            .map(|sub| {
                if let Some(line) = sub.lyrics.first().filter(|l| l.wildcard) {
                    let line = self.build_lyrics_line(&sub.views, line);

                    vec![line; self.verses]
                } else {
                    sub.lyrics
                        .iter()
                        .map(|line| self.build_lyrics_line(&sub.views, line))
                        .collect()
                }
            })
            .collect()
    }

    fn build_lyrics_line(&self, views: &[PulseView], line: &LyricLineIr) -> SectionLyrics {
        let mut tokens = Vec::new();

        if views.is_empty() {
            return SectionLyrics { tokens };
        }

        let mut pulse = 0;
        let mut slot = 0;

        for (lyric_id, column) in line.columns.iter().enumerate() {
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

            let mut text = lyric.content.clone();

            if let Some(ch) = text.chars().last() {
                let has_concat = line
                    .operators
                    .get(lyric_id)
                    .is_some_and(|operator| operator.value == LyricOperatorKind::Concat);

                if ch.is_alphabetic() && has_concat {
                    text.push('-');
                }
            }

            tokens.push(LyricToken {
                start_pulse,
                start_unit,
                end_pulse,
                end_unit,
                text,
                width: lyric.width,
                right_align: lyric.right_align,
                underline: false,
            });
        }

        SectionLyrics { tokens }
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

                self.pulses[index].pulse_offset = offset;
            }

            start = end;
        }
    }

    fn add_start_markers(&mut self, context: &SectionContext) {
        let section = context.section;
        let start = context.start;

        if context.time_changed
            && let Some(time) = section.params.time.as_ref().map(|time| time.value)
        {
            self.pulses[start].markers.push(FlatMarker {
                kind: MarkerKind::TimeSignature,
                glyph: MarkerGlyph::Text(format!("{}/{}", time.top, time.bottom)),
                unit: 0.0,
                voice: None,
            });
        }

        if let Some(keys) = &section.params.key {
            for key in &keys.value {
                let key = &key.value;
                let index = if key.implicit { 0.0 } else { key.start };

                if let Some(index) = context.resolve_index(index, false) {
                    let label = key_label(key.value);

                    self.pending_markers.push((
                        index.pulse,
                        FlatMarker {
                            kind: MarkerKind::Key,
                            glyph: MarkerGlyph::Text(self.locale.key_label(&label)),
                            unit: index.unit,
                            voice: None,
                        },
                    ));
                }
            }
        }

        if let Some(tempos) = &section.params.tempo {
            for tempo in &tempos.value {
                let timed = &tempo.value;
                let tempo = &timed.value;
                let index = if timed.implicit { 0.0 } else { timed.start };

                if let Some(index) = context.resolve_index(index, false) {
                    let (kind, label) = match tempo {
                        ExtendedTempo::Progressive(_) => continue,
                        ExtendedTempo::Static(StaticTempo::Custom(t)) => {
                            (MarkerKind::Bpm, format!("M. {t}."))
                        }
                        ExtendedTempo::Static(_) => (MarkerKind::Tempo, format!("{tempo}.")),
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
    }

    fn add_dynamic_markers(&mut self, context: &SectionContext) {
        for (sub_id, sub) in context.section.items.iter().enumerate() {
            let voice = context.voices[sub_id].first().copied();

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
                    voice,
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
                    voice,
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
                let after = matches!(mark.value, Mark::ToCoda | Mark::Fine);
                let glyph = match mark.value {
                    Mark::Segno => MarkerGlyph::Segno,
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

        for barline in &barlines.value {
            let timed = &barline.value;
            let index = if timed.implicit { 0.0 } else { timed.start };

            if let Some(index) = context.resolve_index(index, false)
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
}

fn build_pulse<'a>(context: &SectionContext<'a>, pulse_id: usize) -> PulseStack<'a> {
    let mut stack = Vec::new();
    let mut accent = PulseAccent::Strong;
    let mut max_column = 1;

    for (sub_id, sub) in context.section.items.iter().enumerate() {
        let voice_columns = sub
            .solfa
            .iter()
            .filter_map(|line| line.pulses.get(pulse_id))
            .map(|pulse| pulse.columns.len())
            .max()
            .unwrap_or(0);

        max_column = max_column.max(voice_columns);

        let voices = sub
            .solfa
            .iter()
            .zip(&context.voices[sub_id])
            .filter_map(|(line, voice)| line.pulses.get(pulse_id).map(|pulse| (*voice, pulse)))
            .collect::<Vec<_>>();

        if let Some((_, first)) = voices.first() {
            accent = first.accent;
        }

        let lyrics = context
            .lyrics
            .get(sub_id)
            .map(|verses| build_pulse_lyrics(verses, pulse_id, context.start))
            .unwrap_or_default();

        stack.push(PulseStackItem {
            lyric_voices: context.voices[sub_id].clone(),
            lyrics,
            voices,
        });
    }

    PulseStack {
        time: context.time,
        measure_start: false,
        section_break: None,
        pulse_offset: 0,
        markers: Vec::new(),
        volta: context.volta.clone(),
        max_column,
        accent,
        stack,
    }
}

fn build_volta(section: &SectionIr) -> Option<FlatVolta> {
    section.params.ending.as_ref().map(|ending| FlatVolta {
        number: ending.value,
        label: section
            .params
            .label
            .as_ref()
            .map(|label| label.value.clone()),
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

fn build_pulse_lyrics(
    verses: &[SectionLyrics],
    pulse_id: usize,
    section_start: usize,
) -> Vec<ShiftedLyrics> {
    verses
        .iter()
        .map(|verse| {
            let tokens = verse
                .tokens
                .iter()
                .filter(|token| token.start_pulse == pulse_id)
                .map(|token| token.apply_offset(section_start))
                .collect();

            ShiftedLyrics { tokens }
        })
        .collect()
}
