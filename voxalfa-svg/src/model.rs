use voxalfa_core::{
    ast::{
        directives::{ElementStyle, LabelAlign, Row},
        lyrics::LyricOperatorKind,
        solfa::PulseAccent,
        symbols::VoiceId,
    },
    data_types::{ProgressiveTempo, TimeSignature, Touch, Voice},
    ir::solfa::PulseIr,
};

use crate::resolver::NoteMetrics;

#[derive(Debug, Clone, Copy, PartialEq)]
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
    pub meter: Option<String>,
    pub rows: Vec<Row>,
}

pub struct PulseStack<'a> {
    pub time: TimeSignature,
    pub accent: PulseAccent,
    pub section_id: usize,
    pub measure_start: bool,
    pub section_break: Option<f32>,
    pub groups: Vec<PulseNoteGroup<'a>>,
    pub markers: Vec<FlatMarker>,
    pub volta: Option<FlatVolta>,
    pub bridge_tones: Vec<BridgeTone>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BridgeTone {
    pub voice: usize,
    pub step: usize,
    pub text: String,
    pub octave: i8,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FlatVolta {
    pub number: usize,
}

#[derive(Debug, Clone)]
pub struct FlatMarker {
    pub unit: f32, // pulse relative index (0-1)
    pub kind: MarkerKind,
    pub glyph: MarkerGlyph,
    pub voice: Option<VoiceInstance>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum MarkerKind {
    TimeSignature,
    Key {
        style: Option<String>,
    },
    Tempo {
        style: Option<String>,
    },
    Bpm,
    Dynamic,
    Touch,
    Jump,
    Mark,
    Label {
        style: Option<String>,
        align: LabelAlign,
    },
}

impl MarkerKind {
    pub fn rank(&self) -> usize {
        match self {
            Self::Touch => 0,
            Self::Dynamic => 1,
            Self::Mark | Self::Jump | Self::Label { .. } => 2,
            Self::TimeSignature | Self::Key { .. } | Self::Tempo { .. } | Self::Bpm => 3,
        }
    }
}

#[derive(Debug, Clone)]
pub enum MarkerGlyph {
    Text(String),
    Touch(Touch),
    Segno,
}

#[derive(Debug, Clone, Copy)]
pub struct PulseNoteUnit<'a> {
    pub voice: VoiceInstance,
    pub pulse: &'a PulseIr,
}

pub struct PulseNoteGroup<'a> {
    pub rows: Vec<PulseNoteUnit<'a>>,
}

#[derive(Debug)]
pub struct LyricBlock {
    pub voices: Vec<VoiceInstance>,
    pub verses: Vec<Vec<LyricToken>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LyricToken {
    pub start_pulse: usize,
    pub start_unit: f32,
    pub end_pulse: usize,
    pub end_unit: f32,
    pub text: String,
    pub width: f32,
    pub operator: Option<LyricOperatorKind>,
    pub underlines: Vec<f32>,
}

#[derive(Debug)]
pub struct Measure {
    pub start: usize,
    pub end: usize,
    pub pulse_width: f32,
    pub pickup_offset: usize,
    pub time: TimeSignature,
}

#[derive(Debug, Default)]
pub struct SystemParams {
    pub first: bool,
    pub measures: Vec<Measure>,
    pub pickup_offset: usize,
}

pub struct System<'a> {
    pub first: bool,
    pub pulses: Vec<SystemPulse<'a>>,
    pub pulse_offsets: Vec<f32>,
    pub time: TimeSignature,
    pub voices: Vec<VoiceInstance>,
    pub lyric_groups: Vec<SystemLyricGroup>,
    pub markers: Vec<SystemMarker>,
    pub spans: Vec<SystemSpan>,
    pub voltas: Vec<SystemVolta>,
    pub pickup_offset: usize,
    pub stretched: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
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

#[derive(Debug, Clone, PartialEq)]
pub struct SystemVolta {
    pub start: usize, // fist pulse
    pub end: usize,   // last pulse + 1
    pub number: usize,
    pub open_start: bool,
    pub open_end: bool,
}

impl SystemVolta {
    pub fn new(start: usize, end: usize, volta: FlatVolta, open_start: bool) -> Self {
        SystemVolta {
            start,
            end,
            number: volta.number,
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
    pub section_id: usize,
    pub measure_start: bool,
    pub section_break: Option<f32>,
    pub pulse_width: f32,
    pub groups: Vec<SystemNoteGroup<'a>>,
    pub bridge_tones: Vec<BridgeTone>,
}

pub struct SystemNoteGroup<'a> {
    pub rows: Vec<PulseNoteUnit<'a>>,
}

pub struct SystemLyricGroup {
    pub voices: Vec<VoiceInstance>,
    pub verses: Vec<Vec<LyricToken>>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SystemVoiceLyrics {
    pub verses: Vec<Vec<LyricToken>>,
}

impl SystemVoiceLyrics {
    pub fn is_empty(&self) -> bool {
        self.verses.iter().all(Vec::is_empty)
    }
}

pub struct ResolvedScore<'a> {
    pub header: HeaderView,
    pub systems: Vec<System<'a>>,
    pub note_metrics: NoteMetrics,
}

#[derive(Debug, Clone, Copy)]
pub enum TextAnchor {
    Start,
    Middle,
    End,
}

impl From<LabelAlign> for TextAnchor {
    fn from(align: LabelAlign) -> Self {
        match align {
            LabelAlign::Start => Self::Start,
            LabelAlign::Center => Self::Middle,
            LabelAlign::End => Self::End,
        }
    }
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
