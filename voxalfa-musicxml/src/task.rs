use voxalfa_core::{
    ast::{
        directives::TempoStyle,
        lyrics::{LyricKind, LyricOperatorKind},
        solfa::{BaseNote, Note as CoreNote},
    },
    data_types::{
        Barline as CoreBarline, BaseKey, Dynamic as CoreDynamics, Jump, Key as KeySignature,
        KeyAccidental, Mark, ProgressiveTempo, TimeSignature, Touch, Voice,
    },
    ir::solfa::NoteKind,
    output::{
        evaluator::PlaybackParams,
        event::{EndingEvent, EventAnchor, EventKind, EventRole, JumpEvent, NoteId, NoteTimeline},
        lyrics::LyricsMap,
        voice::{LyricContext, LyricMatch, NoteContext, VoiceLine},
    },
};

use crate::types::*;

const MIDDLE_C: i8 = 60;
const MEASURE_DIVISION: u16 = 480;

pub struct MeasureTask<'a> {
    voice: Voice,
    key: KeySignature,
    time: TimeSignature,
    initial_tempo: f32,
    items: Vec<MeasureItem>,
    pending_time: Option<TimeSignature>,
    pending_wedge: bool,
    pending_notation: Option<Notations>,
    implicit: bool,
    next_measure: usize,
    result: Vec<Measure>,
    last_note: Option<CoreNote>,
    lyrics_map: &'a LyricsMap<String>,
    tempo_styles: &'a [TempoStyle],
    slur: Option<Position>,
}

impl<'a> MeasureTask<'a> {
    pub fn new(
        voice: Voice,
        params: PlaybackParams,
        lyrics_map: &'a LyricsMap<String>,
        tempo_styles: &'a [TempoStyle],
    ) -> Self {
        Self {
            voice,
            key: params.key,
            time: params.time,
            initial_tempo: params.tempo,
            last_note: None,
            pending_time: None,
            pending_wedge: false,
            pending_notation: None,
            implicit: false,
            next_measure: 1,
            items: Vec::new(),
            result: Vec::new(),
            slur: None,
            lyrics_map,
            tempo_styles,
        }
    }

    pub fn process(mut self, voice_line: VoiceLine<'_>) -> Vec<Measure> {
        for (note_id, note) in voice_line.notes.iter().enumerate() {
            let bounds = MeasureBounds {
                start: note.measure_start,
                end: voice_line
                    .notes
                    .get(note_id + 1)
                    .is_none_or(|next| next.measure_start),
            };

            if note_id == 0 {
                self.implicit = !bounds.start;
                self.set_initial_attributes();
                self.handle_tempo_event(self.initial_tempo, false);
            }

            if bounds.start && note_id > 0 {
                self.insert_measure();
            }

            self.handle_events(&voice_line.timeline, note_id, EventAnchor::Before, bounds);

            let duration = ((MEASURE_DIVISION * note.column.duration as u16) / note.factor as u16)
                / (4 / self.time.bottom as u16);

            let lyrics = self.resole_lyrics(note_id, &voice_line.notes);

            if note.column.underline.left {
                self.slur = Some(Position::Start);
            }

            if note.column.underline.right {
                self.slur = Some(Position::Stop);
            }

            match note.column.note {
                NoteKind::Note(note) => self.handle_note(note, duration, lyrics, false),
                NoteKind::ProlongedNote => self.handle_prolonged_note(duration, lyrics),
                NoteKind::EmptyNote => self.handle_empty_note(duration),
            }

            if self.slur == Some(Position::Start) {
                self.slur = Some(Position::Continue);
            }

            self.handle_events(&voice_line.timeline, note_id, EventAnchor::After, bounds);
            self.handle_pending_updates();
        }

        if !self.items.is_empty() {
            self.insert_measure();
        }

        self.result
    }

    fn set_initial_attributes(&mut self) {
        self.items.push(MeasureItem::Attributes(Attributes {
            divisions: Some(MEASURE_DIVISION),
            key: Some(Key {
                fifths: resolve_fifths(self.key),
            }),
            time: Some(Time {
                beats: self.time.top,
                beat_type: self.time.bottom,
            }),
            clef: Some(Clef::from_voice(self.voice)),
        }));
    }

    fn insert_measure(&mut self) {
        self.push_measure(self.implicit);
        self.implicit = false;
    }

    fn push_measure(&mut self, implicit: bool) {
        let pickup = self.result.is_empty() && implicit;
        let number = if pickup { 0 } else { self.next_measure };

        if !pickup {
            self.next_measure += 1;
        }

        self.result.push(Measure {
            number: number.to_string(),
            implicit: implicit.into(),
            items: std::mem::take(&mut self.items),
        });
    }

    fn has_notes(&self) -> bool {
        self.items
            .iter()
            .any(|item| matches!(item, MeasureItem::Note(_)))
    }

    fn split_measure(&mut self) {
        if !self.has_notes() {
            return;
        }

        self.insert_measure();
        self.implicit = true;
    }

    fn handle_events(
        &mut self,
        timeline: &NoteTimeline,
        note_id: NoteId,
        anchor: EventAnchor,
        bounds: MeasureBounds,
    ) {
        let events = timeline
            .get_events(note_id)
            .filter(|event| event.anchor == anchor)
            .collect::<Vec<_>>();

        for event in &events {
            if let EventKind::Barline(barline) = event.kind {
                self.handle_barline_event(barline, bounds.start);
            }
        }

        for event in events {
            match event.kind {
                EventKind::Key(key) => self.handle_key_change(key),
                EventKind::Jump(jump) => self.handle_jump_event(jump),
                EventKind::Mark(mark) => self.handle_mark(mark, bounds),
                EventKind::Dynamic(dynamic) => self.handle_dynamics_event(dynamic),
                EventKind::Tempo(tempo) => self.handle_tempo_event(tempo, true),
                EventKind::Touch(touch) => self.handle_touch(touch),
                EventKind::Ending(ending) => self.handle_ending(ending, event.role),
                EventKind::ProgressiveTempo(_) if event.role == EventRole::End => {}
                EventKind::ProgressiveTempo(tempo) => self.handle_progressive_tempo(tempo),
                EventKind::TimeSignature(time) => self.pending_time = Some(time),
                _ => {}
            }
        }
    }

    fn handle_key_change(&mut self, key: KeySignature) {
        if self.key == key {
            return;
        }

        self.items.push(MeasureItem::Attributes(Attributes {
            key: Some(Key {
                fifths: resolve_fifths(key),
            }),
            ..Default::default()
        }));

        self.key = key;
    }

    fn handle_jump_event(&mut self, jump: JumpEvent) {
        let direction = match jump.kind {
            Jump::DS(index) => Direction::jump("D.S.", Sound::default().dalsegno_with(index)),
            Jump::DC => Direction::jump("D.C.", Sound::default().dacapo()),
            Jump::DSC => Direction::jump("D.S. al Coda", Sound::default().dalsegno().tocoda()),
            Jump::DSF => Direction::jump("D.S. al Fine", Sound::default().dalsegno().fine()),
            Jump::DCC => Direction::jump("D.C. al Coda", Sound::default().dacapo().tocoda()),
            Jump::DCF => Direction::jump("D.C. al Fine", Sound::default().dacapo().fine()),
        };

        self.items.push(MeasureItem::Direction(direction));
    }

    fn handle_mark(&mut self, mark: Mark, bounds: MeasureBounds) {
        let at_boundary = match mark {
            Mark::Segno(_) | Mark::Coda => bounds.start,
            Mark::Fine | Mark::ToCoda => bounds.end,
        };

        let split_before = !at_boundary && matches!(mark, Mark::Segno(_) | Mark::Coda);
        let split_after = !at_boundary && matches!(mark, Mark::Fine | Mark::ToCoda);

        if split_before {
            self.split_measure();
        }

        self.handle_mark_event(mark);

        if split_after {
            self.split_measure();
        }
    }

    fn handle_mark_event(&mut self, mark: Mark) {
        let direction = match mark {
            Mark::ToCoda => {
                Direction::mark(DirectionType::words("To Coda"), Sound::default().tocoda())
            }
            Mark::Segno(_) => {
                Direction::mark(DirectionType::segno(), Sound::default().segno())
            }
            Mark::Coda => Direction::mark(DirectionType::coda(), Sound::default().coda()),
            Mark::Fine => Direction::mark(DirectionType::words("Fine"), Sound::default().fine()),
        };

        self.items.push(MeasureItem::Direction(direction));
    }

    fn handle_dynamics_event(&mut self, dynamics: CoreDynamics) {
        if dynamics.is_range() {
            let wedge_type = match dynamics {
                _ if self.pending_wedge => WedgeType::Stop,
                CoreDynamics::Cresc => WedgeType::Crescendo,
                _ => WedgeType::Diminuendo,
            };

            let direction = Direction {
                direction_type: vec![DirectionType {
                    wedge: Some(Wedge { r#type: wedge_type }),
                    ..Default::default()
                }],
                ..Default::default()
            };

            self.items.push(MeasureItem::Direction(direction));
            self.pending_wedge = !self.pending_wedge;
        } else {
            let dynamics = Dynamics::from(dynamics);
            let velocity = dynamics.velocity();

            let direction = Direction {
                direction_type: vec![DirectionType::dynamics(dynamics)],
                sound: Some(Sound {
                    dynamics: Some(velocity),
                    ..Default::default()
                }),
                ..Default::default()
            };

            self.items.push(MeasureItem::Direction(direction));
        }
    }

    fn handle_touch(&mut self, touch: Touch) {
        let notations = self.pending_notation.get_or_insert_default();

        if touch == Touch::Fermata {
            notations.fermata = Some(());
        } else {
            notations.articulations = Some(Articulations::from(touch).into());
        }
    }

    fn handle_barline_event(&mut self, barline: CoreBarline, measure_start: bool) {
        if barline != CoreBarline::Double {
            return;
        }

        let item = MeasureItem::Barline(Barline {
            location: BarlineLocation::Right,
            bar_style: Some(BarStyle::LightLight),
            ending: None,
        });

        if !measure_start && self.has_notes() {
            self.items.push(item);
            self.split_measure();
        } else if let Some(measure) = self.result.last_mut() {
            measure.items.push(item);
        } else {
            self.items.push(item);
        }
    }

    fn handle_ending(&mut self, ending: EndingEvent, role: EventRole) {
        let id = ending.id;

        let (location, r#type, content) = match role {
            EventRole::Start => (
                BarlineLocation::Left,
                Position::Start,
                Some(format!("{id}.")),
            ),
            EventRole::End => {
                let r#type = if ending.is_last {
                    Position::Discontinue
                } else {
                    Position::Stop
                };

                (BarlineLocation::Right, r#type, None)
            }
            EventRole::Point => return,
        };

        self.items.push(MeasureItem::Barline(Barline {
            location,
            bar_style: None,
            ending: Some(Ending {
                r#type,
                number: id.to_string(),
                content,
            }),
        }));
    }

    fn handle_progressive_tempo(&mut self, tempo: ProgressiveTempo) {
        let label = format!("{tempo}.");

        self.items.push(MeasureItem::Direction(Direction {
            direction_type: vec![DirectionType::words(&label)],
            ..Default::default()
        }));
    }

    fn handle_pending_updates(&mut self) {
        if let Some(time) = self.pending_time.take() {
            self.items.push(MeasureItem::Attributes(Attributes {
                time: Some(Time {
                    beats: time.top,
                    beat_type: time.bottom,
                }),
                ..Default::default()
            }));

            self.time = time;
        }
    }

    fn handle_tempo_event(&mut self, tempo: f32, use_alias: bool) {
        let alias = use_alias
            .then(|| self.tempo_styles.iter().find(|t| t.value == tempo))
            .flatten();

        let direction_type = match alias {
            Some(value) => DirectionType {
                words: Some(Words {
                    content: value.text.clone(),
                    font_style: Some(FontStyle::Italic),
                }),
                ..Default::default()
            },
            None => DirectionType {
                metronome: Some(Metronome {
                    beat_unit: NoteType::from_factor(self.time.bottom.into()),
                    per_minute: tempo.to_string(),
                }),
                ..Default::default()
            },
        };

        self.items.push(MeasureItem::Direction(Direction {
            direction_type: vec![direction_type],
            sound: Some(Sound {
                tempo: Some(tempo),
                ..Default::default()
            }),
            ..Default::default()
        }));
    }

    fn handle_note(&mut self, note: CoreNote, duration: u16, lyric: Vec<Lyric>, tied: bool) {
        let semitones = MIDDLE_C + note.offset() + self.key.offset() + self.voice.offset();
        let octave = (semitones / 12) - 1;
        let step = self.resolve_step(note.base);
        let natural_semitones = step.semitone_offset() as i8 + (octave + 1) * 12;
        let alter = semitones - natural_semitones;

        let pitch = Pitch {
            step,
            alter,
            octave: octave as u8,
        };

        let mut note_item = Note {
            pitch: Some(pitch),
            duration,
            lyric,
            ..Default::default()
        };

        note_item.notations = self.pending_notation.take();

        if let Some(slur) = self.slur {
            note_item.notations.get_or_insert_default().slur = Some(Slur { r#type: slur });
            self.slur.take_if(|p| *p == Position::Stop);
        }

        if tied {
            note_item.add_tie(Position::Stop);
        }

        self.items.push(MeasureItem::Note(note_item));
        self.last_note = Some(note);
    }

    fn handle_empty_note(&mut self, duration: u16) {
        let last_note = self.items.last_mut().and_then(|i| match i {
            MeasureItem::Note(note) if note.rest.is_some() => Some(note),
            _ => None,
        });

        if let Some(note) = last_note {
            note.duration += duration;
        } else {
            self.items.push(MeasureItem::Note(Note {
                rest: Some(Rest {}),
                duration,
                ..Default::default()
            }));
        }
    }

    fn handle_prolonged_note(&mut self, duration: u16, lyric: Vec<Lyric>) {
        let last_note = self.items.iter_mut().rev().find_map(|i| match i {
            MeasureItem::Note(note) => Some(note),
            _ => None,
        });

        if let Some(note) = last_note {
            note.duration += duration;
        } else if let Some(last_measure) = self.result.last_mut() {
            let prev_note = last_measure.items.iter_mut().rev().find_map(|i| match i {
                MeasureItem::Note(note) => Some(note),
                _ => None,
            });

            if let Some((prev_note, source)) = prev_note.zip(self.last_note) {
                prev_note.add_tie(Position::Start);
                self.handle_note(source, duration, lyric, true);
            }
        }
    }

    fn resole_lyrics(&self, note_id: NoteId, notes: &[NoteContext]) -> Vec<Lyric> {
        let note = &notes[note_id];
        let mut result = Vec::new();

        for (verse_id, current) in note.lyrics.iter().enumerate() {
            if current.kind.is_shared() && current.verse != 1 {
                continue;
            }

            let text = &self.lyrics_map[&current.sid];

            if text.is_empty() {
                continue;
            }

            let name = match current.kind {
                LyricKind::Verse => None,
                LyricKind::Shared => Some("shared".to_string()),
                LyricKind::Refrain => Some("refrain".to_string()),
            };

            let continued = notes.get(note_id + 1).is_some_and(|next| {
                next.lyrics.iter().any(|ctx| {
                    matches!(ctx.match_kind, LyricMatch::Extended | LyricMatch::Implicit)
                        && ctx.verse == current.verse
                        && ctx.kind == current.kind
                })
            });

            let mut lyric = Lyric {
                name,
                number: current.verse,
                ..Default::default()
            };

            if current.match_kind == LyricMatch::Exact {
                let prev = notes.get(..note_id).and_then(|slice| {
                    slice.iter().rev().find_map(|ctx| {
                        ctx.lyrics.get(verse_id).and_then(|lyric| {
                            (lyric.match_kind != LyricMatch::Extended).then_some(lyric)
                        })
                    })
                });

                lyric.syllabic = Some(resolve_syllabic(current, prev));
                lyric.text = Some(text.clone());

                if continued {
                    lyric.extend = Some(Extend {
                        r#type: Position::Start,
                    });
                }
            } else {
                lyric.extend = Some(Extend {
                    r#type: if continued {
                        Position::Continue
                    } else {
                        Position::Stop
                    },
                });
            }

            result.push(lyric);
        }

        result
    }

    fn resolve_step(&self, note_base: BaseNote) -> Step {
        let key_index = match self.key.base {
            BaseKey::C => 0,
            BaseKey::D => 1,
            BaseKey::E => 2,
            BaseKey::F => 3,
            BaseKey::G => 4,
            BaseKey::A => 5,
            BaseKey::B => 6,
        };

        let note_index = match note_base {
            BaseNote::D => 0,
            BaseNote::R => 1,
            BaseNote::M => 2,
            BaseNote::F => 3,
            BaseNote::S => 4,
            BaseNote::L => 5,
            BaseNote::T => 6,
        };

        Step::from(key_index + note_index)
    }
}

#[derive(Debug, Clone, Copy)]
struct MeasureBounds {
    start: bool,
    end: bool,
}

fn resolve_syllabic(current: &LyricContext, prev: Option<&LyricContext>) -> Syllabic {
    if let Some(prev) = prev
        && prev.operator == Some(LyricOperatorKind::Concat)
    {
        match current.operator {
            Some(LyricOperatorKind::Concat) => Syllabic::Middle,
            _ => Syllabic::End,
        }
    } else {
        match current.operator {
            Some(LyricOperatorKind::Concat) => Syllabic::Begin,
            _ => Syllabic::Single,
        }
    }
}

fn resolve_fifths(key: KeySignature) -> i8 {
    match (key.base, key.accidental) {
        (BaseKey::C, KeyAccidental::Flat) => -7,
        (BaseKey::G, KeyAccidental::Flat) => -6,
        (BaseKey::D, KeyAccidental::Flat) => -5,
        (BaseKey::A, KeyAccidental::Flat) => -4,
        (BaseKey::E, KeyAccidental::Flat) => -3,
        (BaseKey::B, KeyAccidental::Flat) => -2,
        (BaseKey::F, KeyAccidental::Neutral) => -1,
        (BaseKey::C, KeyAccidental::Neutral) => 0,
        (BaseKey::G, KeyAccidental::Neutral) => 1,
        (BaseKey::D, KeyAccidental::Neutral) => 2,
        (BaseKey::A, KeyAccidental::Neutral) => 3,
        (BaseKey::E, KeyAccidental::Neutral) => 4,
        (BaseKey::B, KeyAccidental::Neutral) => 5,
        (BaseKey::F, KeyAccidental::Sharp) => 6,
        (BaseKey::C, KeyAccidental::Sharp) => 7,
        _ => panic!("unsupported key: {}", key),
    }
}
