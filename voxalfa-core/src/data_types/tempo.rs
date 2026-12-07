#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ExtendedTempo {
    Progressive(ProgressiveTempo),
    Static(f32),
}

impl TryFrom<String> for ExtendedTempo {
    type Error = ();

    fn try_from(value: String) -> Result<Self, Self::Error> {
        ProgressiveTempo::try_from(value.as_str())
            .map(Self::Progressive)
            .or(value.parse::<f32>().map_err(|_| ()).map(Self::Static))
    }
}

impl std::fmt::Display for ExtendedTempo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Static(value) => write!(f, "{value}"),
            Self::Progressive(value) => write!(f, "{value}"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ProgressiveTempo {
    Rit,
    Rall,
    Accel,
}

impl ProgressiveTempo {
    pub fn ratio(self) -> f32 {
        match self {
            ProgressiveTempo::Rit | ProgressiveTempo::Rall => 0.8,
            ProgressiveTempo::Accel => 1.2,
        }
    }
}

impl TryFrom<&str> for ProgressiveTempo {
    type Error = ();

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "rit" => Ok(Self::Rit),
            "rall" => Ok(Self::Rall),
            "accel" => Ok(Self::Accel),
            _ => Err(()),
        }
    }
}

impl std::fmt::Display for ProgressiveTempo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", format!("{self:?}").to_lowercase())
    }
}
