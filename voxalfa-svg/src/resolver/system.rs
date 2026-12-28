use std::collections::{BTreeMap, BTreeSet, HashSet};

use voxalfa_core::ast::directives::{Pickup, VoiceLabelDisplay};

use crate::{
    model::{
        FlatSpan, FlatVolta, LyricBlock, LyricToken, Measure, PulseStack, System, SystemLyricGroup,
        SystemMarker, SystemNoteGroup, SystemPulse, SystemSpan, SystemVoiceLyrics, SystemVolta,
        VoiceInstance,
    },
    resolver::{PulseId, label::format_voice_names, pulse::PulseResolverOutput},
};

pub struct SystemInput<'a, 'b> {
    pub pulse_output: PulseResolverOutput<'a>,
    pub width_map: BTreeMap<usize, f32>,
    pub voice_labels: &'b BTreeMap<usize, String>,
    pub label_display: VoiceLabelDisplay,
}

#[derive(Debug, Default)]
struct SystemDraft {
    first: bool,
    measures: Vec<Measure>,
    pickup_offset: usize,
}

pub fn build_systems<'a>(
    input: SystemInput<'a, '_>,
    max_width: f32,
    pickup: Pickup,
) -> Vec<System<'a>> {
    let breaks = resolve_group_breaks(&input.pulse_output.pulses);
    let measures = build_measures(&input);
    let measures = split_measures(measures, &breaks);
    let stretch = matches!(pickup, Pickup::Stretch);

    let mut systems = Vec::new();
    let mut width = 0.0;

    let mut draft = SystemDraft {
        first: true,
        ..Default::default()
    };

    for measure in measures {
        let pulse_width = measure.pulse_width;
        let measure_width = (measure.end - measure.start) as f32 * pulse_width;
        let pickup_width = measure.pickup_offset as f32 * pulse_width;

        let overflow_limit = if stretch && !draft.first {
            max_width - pickup_width
        } else {
            max_width
        };

        let overflow = breaks.contains(&measure.start) || width + measure_width > overflow_limit;

        if overflow {
            if !draft.measures.is_empty() {
                let draft = std::mem::take(&mut draft);
                let system = make_system(draft, &input, stretch);

                systems.push(system);
            }

            draft.first = false;
            width = 0.0;
        }

        if !draft.first {
            draft.pickup_offset = measure.pickup_offset;
        }

        width += measure_width;
        draft.measures.push(measure);
    }

    if !draft.measures.is_empty() {
        let system = make_system(draft, &input, stretch);

        systems.push(system);
    }

    scale_systems(&mut systems, stretch);
    fix_barlines(&mut systems);
    filter_labels(&mut systems, input.label_display);

    systems
}

fn resolve_group_breaks(pulses: &[PulseStack]) -> BTreeSet<usize> {
    let mut breaks = BTreeSet::new();
    let mut previous: Option<BTreeMap<usize, bool>> = None;

    for (index, pulse) in pulses.iter().enumerate() {
        let mut layout = BTreeMap::new();

        for group in &pulse.groups {
            for unit in &group.rows {
                layout.insert(unit.voice.id, unit.voice.grouped);
            }
        }

        if let Some(previous) = previous {
            let changed = previous
                .iter()
                .any(|(id, grouped)| layout.get(id).is_some_and(|current| current != grouped));

            if changed {
                breaks.insert(index);
            }
        }

        previous = Some(layout);
    }

    breaks
}

fn build_measures(input: &SystemInput<'_, '_>) -> Vec<Measure> {
    let mut measures = Vec::new();
    let mut start = 0;

    for chunk in input.pulse_output.pulses.chunk_by(|a, b| a.time == b.time) {
        let Some(first) = chunk.first() else { continue };

        let pulse_count: usize = first.time.top.into();
        let pickup_offset = chunk.len() % pulse_count;
        let measure_count = (chunk.len() - pickup_offset) / pulse_count;
        let base_offset = start + pickup_offset;
        let pulse_width = input.width_map[&pulse_count];

        if pickup_offset > 0 {
            measures.push(Measure {
                start,
                end: base_offset,
                time: first.time,
                pulse_width,
                pickup_offset: 0,
            });
        }

        for i in 0..measure_count {
            let offset = base_offset + pulse_count * i;

            measures.push(Measure {
                start: offset,
                end: offset + pulse_count,
                time: first.time,
                pulse_width,
                pickup_offset,
            });
        }

        start += chunk.len();
    }

    measures
}

fn split_measures(measures: Vec<Measure>, breaks: &BTreeSet<usize>) -> Vec<Measure> {
    let mut split = Vec::new();

    for measure in measures {
        let mut split_start = measure.start;
        let mut pickup_offset = measure.pickup_offset;

        for &break_pulse in breaks.range(measure.start + 1..measure.end) {
            split.push(Measure {
                start: split_start,
                end: break_pulse,
                time: measure.time,
                pulse_width: measure.pulse_width,
                pickup_offset,
            });

            split_start = break_pulse;
            pickup_offset = 0;
        }

        split.push(Measure {
            start: split_start,
            end: measure.end,
            time: measure.time,
            pulse_width: measure.pulse_width,
            pickup_offset,
        });
    }

    split
}

fn scale_systems(systems: &mut Vec<System>, stretch_pickup: bool) {
    let system_count = systems.len();

    let max_system_width = systems
        .iter()
        .map(|s| s.pulses.iter().map(|p| p.pulse_width).sum::<f32>())
        .fold(0.0, f32::max);

    let mut prev_system: Option<&System> = None;
    let mut root_pulse = 0;

    for (idx, system) in systems.iter_mut().enumerate() {
        let current = system.pulses.len();

        if system.first {
            root_pulse = current;
        }

        let prev_pulses = prev_system
            .map(|p| p.pulses.len())
            .unwrap_or(current)
            .max(current);

        let denominator = if system.pickup_offset > 0 && !stretch_pickup {
            root_pulse
        } else if idx == system_count - 1 {
            prev_pulses
        } else {
            current
        };

        let width = max_system_width / denominator as f32;
        let mut x = 0.0;

        for idx in 0..system.pulses.len() {
            system.pulse_offsets[idx] = x;
            system.pulses[idx].pulse_width = width;
            x += width;
        }

        prev_system = Some(system);
    }
}

fn fix_barlines(systems: &mut [System]) {
    for index in 1..systems.len() {
        let (prev, current) = systems.split_at_mut(index);

        let first = current[0]
            .pulses
            .first_mut()
            .filter(|pulse| pulse.section_break == Some(0.0));

        if let Some(first) = first {
            first.section_break = None;
            first.double_bar = false;

            if let Some(last) = prev.last_mut().and_then(|system| system.pulses.last_mut()) {
                last.section_break = Some(1.0);
            }
        }
    }
}

fn make_system<'a>(draft: SystemDraft, input: &SystemInput<'a, '_>, stretched: bool) -> System<'a> {
    let time = draft.measures[0].time;
    let layout = SystemLayout::new(&input.pulse_output, draft.measures);
    let (voices, lyric_groups) = layout.lyrics();
    let pulses = layout.system_pulses(&input.width_map);

    let mut pulse_offsets = Vec::with_capacity(pulses.len());
    let mut x = 0.0;

    for pulse in &pulses {
        pulse_offsets.push(x);
        x += pulse.pulse_width;
    }

    let voice_labels = voices
        .iter()
        .map(|voice| {
            let voice_text = format_voice_names(input.voice_labels, &voice.voice_ids);

            (voice.id, voice_text)
        })
        .collect();

    System {
        first: draft.first,
        markers: layout.markers(),
        spans: layout.spans(&input.pulse_output.spans),
        voltas: layout.voltas(),
        pickup_offset: draft.pickup_offset,
        stretched,
        pulses,
        pulse_offsets,
        lyric_groups,
        voices,
        voice_labels,
        time,
    }
}

fn filter_labels(systems: &mut [System], mode: VoiceLabelDisplay) {
    match mode {
        VoiceLabelDisplay::Never => {
            for system in systems {
                system.voice_labels.clear();
            }
        }
        VoiceLabelDisplay::Once => {
            let mut previous: Option<Vec<Vec<usize>>> = None;

            for system in systems {
                let signature = system
                    .voices
                    .iter()
                    .map(|voice| voice.voice_ids.clone())
                    .collect::<Vec<_>>();

                if previous.as_ref() == Some(&signature) {
                    system.voice_labels.clear();
                }

                previous = Some(signature);
            }
        }
        VoiceLabelDisplay::Always => {}
    }
}

struct SystemLayout<'a, 'b> {
    pulses: &'b [PulseStack<'a>],
    lyrics: &'b [LyricBlock],
    measures: Vec<Measure>,
    length: usize,
    start: usize,
    end: usize,
}

impl<'a, 'b> SystemLayout<'a, 'b> {
    fn new(pulse_output: &'b PulseResolverOutput<'a>, measures: Vec<Measure>) -> Self {
        let start = measures[0].start;
        let end = measures.last().map(|l| l.end).unwrap_or(start);

        Self {
            pulses: &pulse_output.pulses,
            lyrics: &pulse_output.lyrics,
            length: end - start,
            measures,
            start,
            end,
        }
    }

    fn pulses(&self) -> impl Iterator<Item = PulseId> {
        self.measures.iter().flat_map(|m| m.start..m.end)
    }

    fn spans(&self, spans: &[FlatSpan]) -> Vec<SystemSpan> {
        spans
            .iter()
            .filter(|span| span.end_pulse >= self.start && span.start_pulse < self.end)
            .map(|span| {
                let ends_after = span.end_pulse >= self.end;

                SystemSpan {
                    kind: span.kind,
                    voice: span.voice.clone(),
                    start: span.start_pulse.saturating_sub(self.start),
                    start_unit: span.start_unit,
                    end: if ends_after {
                        self.length - 1
                    } else {
                        (span.end_pulse - self.start).min(self.length - 1)
                    },
                    end_unit: if ends_after { 1.0 } else { span.end_unit },
                    fits: span.start_pulse >= self.start && span.end_pulse < self.end,
                    continued: span.start_pulse < self.start,
                }
            })
            .collect()
    }

    fn system_pulses(&self, width_map: &BTreeMap<usize, f32>) -> Vec<SystemPulse<'a>> {
        self.pulses()
            .enumerate()
            .map(|(local, index)| {
                let pulse = &self.pulses[index];

                let stack = pulse
                    .groups
                    .iter()
                    .map(|sub| SystemNoteGroup {
                        rows: sub.rows.clone(),
                    })
                    .collect();

                SystemPulse {
                    accent: pulse.accent,
                    section_id: pulse.section_id,
                    measure_start: pulse.measure_start,
                    section_break: pulse.section_break,
                    double_bar: pulse.section_break == Some(0.0)
                        || (local > 0 && pulse.double_bar),
                    pulse_width: width_map[&pulse.time.top.into()],
                    groups: stack,
                    bridge_tones: pulse.bridge_tones.clone(),
                }
            })
            .collect()
    }

    fn markers(&self) -> Vec<SystemMarker> {
        self.pulses()
            .enumerate()
            .flat_map(|(pulse, global)| {
                self.pulses[global]
                    .markers
                    .iter()
                    .map(move |marker| SystemMarker {
                        pulse,
                        unit: marker.unit,
                        kind: marker.kind.clone(),
                        glyph: marker.glyph.clone(),
                        voice: marker.voice.clone(),
                    })
            })
            .collect()
    }

    fn voltas(&self) -> Vec<SystemVolta> {
        let mut voltas = Vec::new();
        let mut current: Option<(usize, FlatVolta)> = None;

        let first = self
            .pulses
            .get(self.start)
            .and_then(|pulse| pulse.volta.as_ref());

        let previous = self
            .start
            .checked_sub(1)
            .and_then(|pulse| self.pulses.get(pulse))
            .and_then(|pulse| pulse.volta.as_ref());

        let continues_previous = first.is_some() && first == previous;

        for (local, global) in self.pulses().enumerate() {
            let Some(volta) = &self.pulses[global].volta else {
                if let Some((start, volta)) = current.take() {
                    voltas.push(SystemVolta::new(
                        start,
                        local,
                        volta,
                        continues_previous && start == 0,
                    ));
                }

                continue;
            };

            if current.as_ref().is_some_and(|(_, active)| active == volta) {
                continue;
            }

            if let Some((start, active)) = current.take() {
                voltas.push(SystemVolta::new(
                    start,
                    local,
                    active,
                    continues_previous && start == 0,
                ));
            }

            current = Some((local, volta.clone()));
        }

        if let Some((start, volta)) = current {
            voltas.push(SystemVolta::new(
                start,
                self.length,
                volta,
                continues_previous && start == 0,
            ));
        }

        if let Some(last) = voltas.last_mut() {
            let continues = self
                .pulses
                .get(self.end)
                .and_then(|pulse| pulse.volta.as_ref())
                .is_some_and(|volta| volta.number == last.number);

            let last_of_piece = self.pulses[self.end..]
                .iter()
                .all(|pulse| pulse.volta.is_none());

            last.open_end = continues || last_of_piece;
        }

        voltas
    }

    fn lyrics(&self) -> (Vec<VoiceInstance>, Vec<SystemLyricGroup>) {
        let voices = self.resolve_voice_set();
        let lyric_voices = self.resolve_lyric_voices(&voices);
        let voice_lyrics = self.collect_lyrics(&lyric_voices);
        let groups = merge_lyric_groups(&lyric_voices, &voice_lyrics);

        (voices, groups)
    }

    fn resolve_lyric_voices(&self, voices: &[VoiceInstance]) -> Vec<VoiceInstance> {
        let active = self
            .pulses()
            .flat_map(|pulse_id| &self.pulses[pulse_id].groups)
            .flat_map(|group| &group.rows)
            .filter(|unit| unit.pulse.columns.iter().any(|column| !column.is_empty()))
            .map(|unit| unit.voice.id)
            .collect::<HashSet<_>>();

        voices
            .iter()
            .filter(|voice| active.contains(&voice.id))
            .cloned()
            .collect()
    }

    fn resolve_voice_set(&self) -> Vec<VoiceInstance> {
        let mut seen = HashSet::new();

        let mut voices = self
            .pulses()
            .flat_map(|pulse_id| &self.pulses[pulse_id].groups)
            .flat_map(|group| &group.rows)
            .map(|unit| unit.voice.clone())
            .filter(|voice| seen.insert(voice.id))
            .collect::<Vec<_>>();

        voices.sort_by_key(|voice| voice.id);
        voices
    }

    fn collect_lyrics(&self, voices: &[VoiceInstance]) -> Vec<SystemVoiceLyrics> {
        let mut voice_lyrics = vec![SystemVoiceLyrics::default(); voices.len()];

        for block in self.lyrics {
            let verses = self.get_system_verses(block);

            for voice in &block.voices {
                let Some(index) = voices.iter().position(|item| item.id == voice.id) else {
                    continue;
                };

                let target = &mut voice_lyrics[index].verses;

                if target.len() < verses.len() {
                    target.resize_with(verses.len(), Vec::new);
                }

                for (verse, tokens) in verses.iter().enumerate() {
                    target[verse].extend(tokens.iter().cloned());
                }
            }
        }

        voice_lyrics
    }

    fn get_system_verses(&self, block: &LyricBlock) -> Vec<Vec<LyricToken>> {
        let mut verses = Vec::with_capacity(block.verses.len());

        for tokens in &block.verses {
            let mut verse = Vec::new();

            for token in tokens {
                if token.text.is_empty() || !(self.start..self.end).contains(&token.start_pulse) {
                    continue;
                }

                verse.push(self.make_system_lyric_token(token));
            }

            verses.push(verse);
        }

        verses
    }

    fn make_system_lyric_token(&self, token: &LyricToken) -> LyricToken {
        let start = token.start_pulse - self.start;
        let end = token
            .end_pulse
            .saturating_sub(self.start)
            .min(self.length - 1);

        let end_unit = if token.end_pulse >= self.end {
            1.0
        } else {
            token.end_unit
        };

        LyricToken {
            start_pulse: start,
            start_unit: token.start_unit,
            end_pulse: end,
            end_unit,
            text: token.text.clone(),
            width: token.width,
            operator: token.operator,
            underlines: token.underlines.clone(),
        }
    }
}

fn merge_lyric_groups(
    voices: &[VoiceInstance],
    voice_lyrics: &[SystemVoiceLyrics],
) -> Vec<SystemLyricGroup> {
    let mut groups = Vec::new();
    let mut start = 0;

    for group in voice_lyrics.chunk_by(|lhs, rhs| lhs == rhs) {
        let end = start + group.len();

        if let Some(first) = group.first().filter(|v| !v.is_empty()) {
            groups.push(SystemLyricGroup {
                voices: voices[start..end].to_vec(),
                verses: first.verses.clone(),
            });
        }

        start = end;
    }

    groups
}
