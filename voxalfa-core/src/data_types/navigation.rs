#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Jump {
    DS(u8),
    DC,
    DSC,
    DSF,
    DCC,
    DCF,
}

impl Jump {
    pub fn target_mark(&self) -> Option<Mark> {
        match self {
            Jump::DSF | Jump::DCF => Some(Mark::Fine),
            Jump::DSC | Jump::DCC => Some(Mark::ToCoda),
            _ => None,
        }
    }

    pub fn segno(&self) -> Option<u8> {
        match self {
            Jump::DS(index) => Some(*index),
            Jump::DSC | Jump::DSF => Some(0),
            _ => None,
        }
    }
}

impl TryFrom<String> for Jump {
    type Error = ();

    fn try_from(value: String) -> Result<Self, Self::Error> {
        match value.as_str() {
            "DS" => Ok(Self::DS(0)),
            "DC" => Ok(Self::DC),
            "DSC" => Ok(Self::DSC),
            "DSF" => Ok(Self::DSF),
            "DCC" => Ok(Self::DCC),
            "DCF" => Ok(Self::DCF),
            _ => {
                let index = value
                    .strip_prefix("DS")
                    .and_then(|n| n.parse().ok())
                    .ok_or(())?;

                Ok(Self::DS(index))
            }
        }
    }
}

impl std::fmt::Display for Jump {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::DS(0) => write!(f, "DS"),
            Self::DS(index) => write!(f, "DS{index}"),
            Self::DC => write!(f, "DC"),
            Self::DSC => write!(f, "DSC"),
            Self::DSF => write!(f, "DSF"),
            Self::DCC => write!(f, "DCC"),
            Self::DCF => write!(f, "DCF"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    Segno(u8),
    Coda,
    Fine,
    ToCoda,
}

impl Mark {
    pub fn id(&self) -> Option<u8> {
        match self {
            Mark::Segno(index) => Some(*index),
            _ => None,
        }
    }

    pub fn is_after(&self) -> bool {
        matches!(self, Mark::ToCoda | Mark::Fine)
    }
}

impl TryFrom<String> for Mark {
    type Error = ();

    fn try_from(value: String) -> Result<Self, Self::Error> {
        match value.as_str() {
            "S" => Ok(Self::Segno(0)),
            "C" => Ok(Self::Coda),
            "F" => Ok(Self::Fine),
            "TC" => Ok(Self::ToCoda),
            _ => {
                let index = value
                    .strip_prefix('S')
                    .and_then(|n| n.parse().ok())
                    .ok_or(())?;

                Ok(Self::Segno(index))
            }
        }
    }
}

impl std::fmt::Display for Mark {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Segno(0) => write!(f, "S"),
            Self::Segno(index) => write!(f, "S{index}"),
            Self::Coda => write!(f, "C"),
            Self::Fine => write!(f, "F"),
            Self::ToCoda => write!(f, "TC"),
        }
    }
}
