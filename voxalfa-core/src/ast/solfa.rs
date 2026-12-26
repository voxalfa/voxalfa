use crate::{
    ast::symbols::{ScopeId, SymbolRef},
    data_types::{Key, Voice},
};

#[derive(Debug, Clone, Copy)]
pub enum LineVoice {
    Single(Voice),
    Group,
}

#[derive(Debug)]
pub struct SolfaLine {
    pub sid: ScopeId,
    pub voice: SymbolRef<LineVoice>,
    pub pulses: Vec<Pulse>,
}

#[derive(Debug)]
pub struct Pulse {
    pub sid: ScopeId,
    pub accent: SymbolRef<PulseAccent>,
    pub tokens: Vec<PulseToken>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PulseAccent {
    Strong, // |
    Medium, // !
    Weak,   // :
}

impl std::fmt::Display for PulseAccent {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PulseAccent::Strong => write!(f, "|"),
            PulseAccent::Medium => write!(f, "!"),
            PulseAccent::Weak => write!(f, ":"),
        }
    }
}

pub type PulseToken = SymbolRef<PulseTokenKind>;

#[derive(Debug)]
pub enum PulseTokenKind {
    Note(Note),
    ProlongedNote,
    HalfDivision,
    QuarterDivision,
    UnderlineMarker,
}

impl PulseTokenKind {
    pub fn is_beat_divider(&self) -> bool {
        matches!(
            self,
            PulseTokenKind::QuarterDivision | PulseTokenKind::HalfDivision
        )
    }

    pub fn is_underline(&self) -> bool {
        matches!(self, Self::UnderlineMarker)
    }

    pub fn is_prolongation(&self) -> bool {
        matches!(self, Self::ProlongedNote)
    }

    pub fn is_note(&self) -> bool {
        matches!(
            self,
            PulseTokenKind::Note(_) | PulseTokenKind::ProlongedNote
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BaseNote {
    D,
    R,
    M,
    F,
    S,
    L,
    T,
}

impl BaseNote {
    pub fn offset(self) -> i8 {
        match self {
            BaseNote::D => 0,
            BaseNote::R => 2,
            BaseNote::M => 4,
            BaseNote::F => 5,
            BaseNote::S => 7,
            BaseNote::L => 9,
            BaseNote::T => 11,
        }
    }
}

impl std::fmt::Display for BaseNote {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BaseNote::D => write!(f, "d"),
            BaseNote::R => write!(f, "r"),
            BaseNote::M => write!(f, "m"),
            BaseNote::F => write!(f, "f"),
            BaseNote::S => write!(f, "s"),
            BaseNote::L => write!(f, "l"),
            BaseNote::T => write!(f, "t"),
        }
    }
}

impl TryFrom<&str> for BaseNote {
    type Error = ();

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "d" => Ok(Self::D),
            "r" => Ok(Self::R),
            "m" => Ok(Self::M),
            "f" => Ok(Self::F),
            "s" => Ok(Self::S),
            "l" => Ok(Self::L),
            "t" => Ok(Self::T),
            _ => Err(()),
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub enum NoteVariation {
    #[default]
    Base,
    Raised(RaisedSpelling),
    Lowered,
}

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub enum RaisedSpelling {
    #[default]
    I,
    E,
}

impl NoteVariation {
    pub fn offset(self) -> i8 {
        match self {
            NoteVariation::Base => 0,
            NoteVariation::Raised(_) => 1,
            NoteVariation::Lowered => -1,
        }
    }
}

impl TryFrom<&str> for NoteVariation {
    type Error = ();

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "a" => Ok(Self::Lowered),
            "i" => Ok(Self::Raised(RaisedSpelling::I)),
            "e" => Ok(Self::Raised(RaisedSpelling::E)),
            _ => Err(()),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Note {
    pub base: BaseNote,
    pub variation: NoteVariation,
    pub octave: i8,
}

impl TryFrom<&str> for Note {
    type Error = ();

    fn try_from(s: &str) -> Result<Self, Self::Error> {
        let base_str = s.get(..1).ok_or(())?;
        let base = BaseNote::try_from(base_str).map_err(|_| ())?;

        let variation = s
            .find(['i', 'a', 'e'])
            .and_then(|idx| s.get(idx..=idx))
            .map(NoteVariation::try_from)
            .transpose()
            .map_err(|_| ())?
            .unwrap_or_default();

        let octave = s
            .strip_prefix(char::is_alphabetic)
            .and_then(|n| n.replace('+', "").parse::<i8>().ok())
            .unwrap_or_default();

        Ok(Note {
            base,
            variation,
            octave,
        })
    }
}

impl Note {
    pub fn text(&self) -> String {
        let variation_str = match self.variation {
            NoteVariation::Base => "",
            NoteVariation::Raised(RaisedSpelling::I) => "i",
            NoteVariation::Raised(RaisedSpelling::E) => "e",
            NoteVariation::Lowered => "a",
        };

        format!("{}{variation_str}", self.base)
    }

    pub fn offset(&self) -> i8 {
        self.base.offset() + self.variation.offset() + 12 * self.octave
    }

    pub fn transpose(&self, old_key: Key, new_key: Key, spelling: RaisedSpelling) -> Note {
        let relative = new_key.offset() as i16 + self.offset() as i16 - old_key.offset() as i16;
        let semitone = relative.rem_euclid(12) as usize;
        let octave = relative.div_euclid(12) as i8;

        let (base, variation) = match semitone {
            0 => (BaseNote::D, NoteVariation::Base),
            1 => (BaseNote::D, NoteVariation::Raised(spelling)),
            2 => (BaseNote::R, NoteVariation::Base),
            3 => (BaseNote::R, NoteVariation::Raised(spelling)),
            4 => (BaseNote::M, NoteVariation::Base),
            5 => (BaseNote::F, NoteVariation::Base),
            6 => (BaseNote::F, NoteVariation::Raised(spelling)),
            7 => (BaseNote::S, NoteVariation::Base),
            8 => (BaseNote::S, NoteVariation::Raised(spelling)),
            9 => (BaseNote::L, NoteVariation::Base),
            10 => (BaseNote::T, NoteVariation::Lowered),
            _ => (BaseNote::T, NoteVariation::Base),
        };

        Note {
            base,
            variation,
            octave,
        }
    }
}
