use voxalfa_core::{
    ast::{
        directives::{ElementStyle, Row},
        solfa::PulseAccent,
        symbols::VoiceId,
    },
    data_types::{ProgressiveTempo, TimeSignature, Touch, Voice},
    ir::solfa::PulseIr,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VoiceInstance {
    pub id: VoiceId,
    pub role: Voice,
}

#[derive(Debug, Clone, Default)]
pub struct HeaderView {
    pub title: Option<String>,
    pub authors: Vec<String>,
    pub composers: Vec<String>,
    pub arrangers: Vec<String>,
    pub language: Option<String>,
    pub description: Option<String>,
    pub key: Option<String>,
    pub time: Option<String>,
    pub tempo: Option<String>,
    pub is_bpm: bool,
    pub meter: Option<String>,
    pub rows: Vec<Row>,
}

pub struct PulseStack<'a> {
    pub time: TimeSignature,
    pub accent: PulseAccent,
    pub measure_start: bool,
    pub section_break: Option<f32>,
    pub pulse_offset: usize,
    pub stack: Vec<PulseStackItem<'a>>,
    pub markers: Vec<FlatMarker>,
    pub volta: Option<FlatVolta>,
    pub max_column: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlatVolta {
    pub number: usize,
    pub label: Option<String>,
}

#[derive(Debug, Clone)]
pub struct FlatMarker {
    pub kind: MarkerKind,
    pub glyph: MarkerGlyph,
    pub index: f32, // pulse relative index (0-1)
    pub voice: Option<VoiceInstance>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarkerKind {
    TimeSignature,
    Key,
    Tempo,
    Bpm,
    Dynamic,
    Touch,
    Jump,
    Mark,
}

impl MarkerKind {
    pub fn rank(self) -> usize {
        match self {
            Self::Touch => 0,
            Self::Dynamic => 1,
            Self::Mark | Self::Jump => 2,
            Self::TimeSignature | Self::Key | Self::Tempo | Self::Bpm => 3,
        }
    }
}

#[derive(Debug, Clone)]
pub enum MarkerGlyph {
    Text(String),
    Touch(Touch),
    Segno,
}

pub struct PulseStackItem<'a> {
    pub voices: Vec<(VoiceInstance, &'a PulseIr)>,
    pub lyric_voices: Vec<VoiceInstance>,
    pub lyrics: Vec<ShiftedLyrics>,
}

#[derive(Debug, Clone)]
pub struct LyricLine {
    pub tokens: Vec<LyricToken>,
}

#[derive(Debug)]
pub struct ShiftedLyrics {
    pub tokens: Vec<LyricToken>, // tokens with absolute pulse indices
}

#[derive(Debug, Clone)]
pub struct LyricToken {
    pub start_pulse: usize,
    pub start_unit: f32,
    pub end_pulse: usize,
    pub end_unit: f32,
    pub text: String,
    pub width: f32,
    pub right_align: bool,
    pub underline: bool,
}

impl LyricToken {
    pub fn apply_offset(&self, pulse_offset: usize) -> Self {
        let mut token = self.clone();
        token.start_pulse += pulse_offset;
        token.end_pulse += pulse_offset;
        token
    }
}

#[derive(Debug)]
pub struct Measure {
    pub start: usize,
    pub end: usize,
}

pub struct PulseResolverData<'a> {
    pub pulses: Vec<PulseStack<'a>>,
    pub spans: Vec<FlatSpan>,
    pub verses: usize,
}

pub struct System<'a> {
    pub pulses: Vec<SystemPulse<'a>>,
    pub pulse_offsets: Vec<f32>,
    pub time: TimeSignature,
    pub voices: Vec<VoiceInstance>,
    pub lyric_groups: Vec<SystemLyricGroup>,
    pub markers: Vec<SystemMarker>,
    pub spans: Vec<SystemSpan>,
    pub voltas: Vec<SystemVolta>,
    pub pulse_offset: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpanKind {
    Cresc,
    Decresc,
    Dim,
    Progressive(ProgressiveTempo),
}

impl SpanKind {
    pub fn is_tempo(&self) -> bool {
        matches!(self, Self::Progressive(_))
    }

    pub fn rank(self) -> usize {
        if self.is_tempo() { 3 } else { 1 }
    }

    pub fn label(&self) -> String {
        match self {
            Self::Cresc => "cresc".to_string(),
            Self::Decresc => "decresc".to_string(),
            Self::Dim => "dim".to_string(),
            Self::Progressive(tempo) => tempo.to_string(),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct FlatSpan {
    pub kind: SpanKind,
    pub voice: Option<VoiceInstance>,
    pub start_pulse: usize,
    pub start_unit: f32,
    pub end_pulse: usize,
    pub end_unit: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct SystemSpan {
    pub kind: SpanKind,
    pub voice: Option<VoiceInstance>,
    pub start: usize,
    pub start_unit: f32,
    pub end: usize,
    pub end_unit: f32,
    pub fits: bool,
    pub continued: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SystemVolta {
    pub start: usize, // fist pulse
    pub end: usize,   // last pulse + 1
    pub number: usize,
    pub label: Option<String>,
    pub open_start: bool,
    pub open_end: bool,
}

impl SystemVolta {
    pub fn new(start: usize, end: usize, volta: FlatVolta, open_start: bool) -> Self {
        SystemVolta {
            start,
            end,
            number: volta.number,
            label: volta.label,
            open_start,
            open_end: false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct SystemMarker {
    pub pulse: usize,
    pub unit: f32,
    pub kind: MarkerKind,
    pub glyph: MarkerGlyph,
    pub voice: Option<VoiceInstance>,
}

pub struct SystemPulse<'a> {
    pub accent: PulseAccent,
    pub measure_start: bool,
    pub section_break: Option<f32>,
    pub pulse_width: f32,
    pub stack: Vec<SystemPulseStackItem<'a>>,
}

pub struct SystemPulseStackItem<'a> {
    pub voices: Vec<(VoiceInstance, &'a PulseIr)>,
}

pub struct SystemLyricGroup {
    pub voices: Vec<VoiceInstance>,
    pub verses: Vec<Vec<SystemLyricToken>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SystemLyricToken {
    pub start: usize,
    pub start_unit: f32,
    pub end: usize,
    pub end_unit: f32,
    pub text: String,
    pub width: f32,
    pub right_align: bool,
    pub underline: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SystemVoiceLyrics {
    pub verses: Vec<Vec<SystemLyricToken>>,
}

impl SystemVoiceLyrics {
    pub fn new(verse_count: usize) -> Self {
        Self {
            verses: vec![Vec::new(); verse_count],
        }
    }

    pub fn is_empty(&self) -> bool {
        self.verses.iter().all(Vec::is_empty)
    }
}

pub struct ResolvedScore<'a> {
    pub header: HeaderView,
    pub systems: Vec<System<'a>>,
    pub lead_width: f32,
}

#[derive(Debug, Clone, Copy)]
pub enum TextAnchor {
    Start,
    Middle,
    End,
}

impl TextAnchor {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Middle => "middle",
            Self::End => "end",
        }
    }

    pub fn align_x(self, x: f32, style: &ElementStyle) -> f32 {
        match self {
            Self::Start => x + style.left(),
            Self::Middle => x + (style.left() - style.right()) / 2.0,
            Self::End => x - style.right(),
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct TextUnderline {
    pub width: f32,
    pub thickness: f32,
    pub offset: f32,
}
