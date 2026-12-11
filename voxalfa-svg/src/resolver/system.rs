use voxalfa_core::{ast::directives::Pickup, data_types::TimeSignature};

use crate::{
    model::{
        FlatSpan, FlatVolta, LyricBlock, LyricToken, Measure, PulseStack, System, SystemLyricGroup,
        SystemMarker, SystemNoteGroup, SystemPulse, SystemSpan, SystemVoiceLyrics, SystemVolta,
        VoiceInstance,
    },
    resolver::{PulseId, pulse::PulseResolverOutput},
};

pub fn build_systems<'a>(
    pulse_output: PulseResolverOutput<'a>,
    pulse_width: f32,
    max_width: f32,
    pickup: Pickup,
) -> Vec<System<'a>> {
    let mut measures: Vec<Measure> = Vec::new();
    let mut start = 0;

    for (index, pulse) in pulse_output.pulses.iter().enumerate() {
        if pulse.measure_start || pulse.time != pulse_output.pulses[start].time {
            measures.push(Measure { start, end: index });
            start = index;
        }
    }

    if start < pulse_output.pulses.len() {
        measures.push(Measure {
            start,
            end: pulse_output.pulses.len(),
        });
    }

    let stretch_pickup = matches!(pickup, Pickup::Stretch);

    let mut systems = Vec::new();
    let mut sys_measures = Vec::new();
    let mut width = 0.0;
    let mut time: Option<TimeSignature> = None;
    let mut first_system = true;
    let mut pickup_offset = 0;

    for measure in measures {
        let config = &pulse_output.pulses[measure.start];
        let measure_time = config.time;
        let pulse_offset = config.pulse_offset;

        let measure_width = (measure.end - measure.start) as f32 * pulse_width;
        let time_changed = time.is_some_and(|current| current != measure_time);

        let pickup_width = pickup_offset as f32 * pulse_width;
        let stretch = stretch_pickup;

        let overflow_limit = if stretch && !first_system {
            max_width - pickup_width
        } else {
            max_width
        };

        let overflow = width + measure_width > overflow_limit;

        let offset = if !stretch && !first_system {
            pickup_offset
        } else {
            0
        };

        if time_changed {
            if !sys_measures.is_empty() {
                systems.push(make_system(
                    first_system,
                    &pulse_output,
                    std::mem::take(&mut sys_measures),
                    pulse_width,
                    offset,
                ));
            }

            first_system = true;
            pickup_offset = pulse_offset;
            width = 0.0;
        } else if overflow {
            systems.push(make_system(
                first_system,
                &pulse_output,
                std::mem::take(&mut sys_measures),
                pulse_width,
                offset,
            ));

            first_system = false;
            width = 0.0;
        } else if time.is_none() {
            pickup_offset = pulse_offset;
        }

        time = Some(measure_time);
        sys_measures.push(measure);
        width += measure_width;
    }

    if !sys_measures.is_empty() {
        let stretch = stretch_pickup;

        let offset = if !stretch && !first_system {
            pickup_offset
        } else {
            0
        };

        systems.push(make_system(
            first_system,
            &pulse_output,
            sys_measures,
            pulse_width,
            offset,
        ));
    }

    scale_systems(&mut systems, stretch_pickup);

    systems
}

fn scale_systems(systems: &mut Vec<System>, stretch_pickup: bool) {
    let max_system_width = systems
        .iter()
        .map(|s| s.pulses.iter().map(|p| p.pulse_width).sum::<f32>())
        .fold(0.0, f32::max);

    let mut prev_system: Option<&System> = None;
    let mut root_pulse = 0;

    for system in systems.iter_mut() {
        let current = system.pulses.len();

        if system.first {
            root_pulse = current;
        }

        let denominator = if !system.first && !stretch_pickup {
            root_pulse
        } else {
            prev_system
                .and_then(|p| (!p.first).then_some(p.pulses.len()))
                .unwrap_or(current)
                .max(current)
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

fn make_system<'a>(
    first: bool,
    pulse_output: &PulseResolverOutput<'a>,
    measures: Vec<Measure>,
    pulse_width: f32,
    pulse_offset: usize,
) -> System<'a> {
    let time = pulse_output.pulses[measures[0].start].time;
    let layout = SystemLayout::new(pulse_output, measures);
    let (voices, lyric_groups) = layout.lyrics();
    let pulses = layout.system_pulses(pulse_width);

    let mut pulse_offsets = Vec::with_capacity(pulses.len());
    let mut x = 0.0;

    for pulse in &pulses {
        pulse_offsets.push(x);
        x += pulse.pulse_width;
    }

    System {
        first,
        pulses,
        pulse_offsets,
        markers: layout.markers(),
        spans: layout.spans(&pulse_output.spans),
        voltas: layout.voltas(),
        pulse_offset,
        lyric_groups,
        voices,
        time,
    }
}

struct SystemLayout<'a, 'b> {
    pulses: &'b [PulseStack<'a>],
    lyrics: &'b [LyricBlock],
    measures: Vec<Measure>,
    verses: usize,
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
            verses: pulse_output.verses,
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
                    voice: span.voice,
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

    fn system_pulses(&self, pulse_width: f32) -> Vec<SystemPulse<'a>> {
        self.pulses()
            .map(|index| {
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
                    measure_start: pulse.measure_start,
                    section_break: pulse.section_break,
                    pulse_width,
                    groups: stack,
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
                        voice: marker.voice,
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
                .is_some_and(|volta| volta.number == last.number && volta.label == last.label);

            let last_of_piece = self.pulses[self.end..]
                .iter()
                .all(|pulse| pulse.volta.is_none());

            last.open_end = continues || last_of_piece;
        }

        voltas
    }

    fn lyrics(&self) -> (Vec<VoiceInstance>, Vec<SystemLyricGroup>) {
        let voices = self.resolve_voice_set();
        let voice_lyrics = self.collect_lyrics(&voices);
        let groups = merge_lyric_groups(&voices, &voice_lyrics);

        (voices, groups)
    }

    fn resolve_voice_set(&self) -> Vec<VoiceInstance> {
        let mut voices: Vec<VoiceInstance> = Vec::new();

        for pulse_id in self.pulses() {
            for group in &self.pulses[pulse_id].groups {
                for &(voice, _) in &group.rows {
                    if !voices.iter().any(|item| item.id == voice.id) {
                        voices.push(voice);
                    }
                }
            }
        }

        voices
    }

    fn collect_lyrics(&self, voices: &[VoiceInstance]) -> Vec<SystemVoiceLyrics> {
        let mut voice_lyrics = vec![SystemVoiceLyrics::new(self.verses); voices.len()];

        for block in self.lyrics {
            let verses = self.get_system_verses(block);

            for voice in &block.voices {
                let Some(index) = voices.iter().position(|item| item.id == voice.id) else {
                    continue;
                };

                for (verse, tokens) in verses.iter().enumerate() {
                    voice_lyrics[index].verses[verse].extend(tokens.iter().cloned());
                }
            }
        }

        voice_lyrics
    }

    fn get_system_verses(&self, block: &LyricBlock) -> Vec<Vec<LyricToken>> {
        let mut verses = vec![Vec::new(); self.verses];

        for (verse, tokens) in block.verses.iter().enumerate() {
            for token in tokens {
                if token.text.is_empty() || !(self.start..self.end).contains(&token.start_pulse) {
                    continue;
                }

                let token = self.make_system_lyric_token(token);

                verses[verse].push(token);
            }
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
