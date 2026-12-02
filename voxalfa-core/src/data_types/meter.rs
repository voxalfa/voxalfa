use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Meter {
    SM,
    CM,
    LM,
    PM,
    SMD,
    CMD,
    LMD,
    PMD,
    Numeric(Vec<usize>),
}

impl Meter {
    pub fn to_source(&self) -> String {
        match self {
            Self::SM => "SM".to_string(),
            Self::CM => "CM".to_string(),
            Self::LM => "LM".to_string(),
            Self::PM => "PM".to_string(),
            Self::SMD => "SMD".to_string(),
            Self::CMD => "CMD".to_string(),
            Self::LMD => "LMD".to_string(),
            Self::PMD => "PMD".to_string(),
            Self::Numeric(items) => items
                .iter()
                .map(|item| item.to_string())
                .collect::<Vec<_>>()
                .join(","),
        }
    }
}

impl TryFrom<String> for Meter {
    type Error = ();

    fn try_from(value: String) -> Result<Self, Self::Error> {
        let value = value.trim().to_uppercase().replace('.', "");

        match value.as_str() {
            "S" | "SM" => Ok(Self::SM),
            "C" | "CM" => Ok(Self::CM),
            "L" | "LM" => Ok(Self::LM),
            "P" | "PM" => Ok(Self::PM),
            "SD" | "SMD" => Ok(Self::SMD),
            "CD" | "CMD" => Ok(Self::CMD),
            "LD" | "LMD" => Ok(Self::LMD),
            "PD" | "PMD" => Ok(Self::PMD),
            _ => Err(()),
        }
    }
}

impl fmt::Display for Meter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SM => write!(f, "S.M."),
            Self::CM => write!(f, "C.M."),
            Self::LM => write!(f, "L.M."),
            Self::PM => write!(f, "P.M."),
            Self::SMD => write!(f, "S.M.D."),
            Self::CMD => write!(f, "C.M.D."),
            Self::LMD => write!(f, "L.M.D."),
            Self::PMD => write!(f, "P.M.D."),
            Self::Numeric(items) => write_numeric(items, f),
        }
    }
}

fn write_numeric(items: &[usize], f: &mut fmt::Formatter<'_>) -> fmt::Result {
    let (items, doubled) = match items.split_at_checked(items.len() / 2) {
        Some((first, second)) if items.len() >= 8 && first == second => (first, true),
        _ => (items, false),
    };

    for item in items {
        write!(f, "{item}.")?;
    }

    if doubled {
        write!(f, "D.")?;
    }

    Ok(())
}
