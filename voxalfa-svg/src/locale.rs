use voxalfa_core::ast::solfa::RaisedSpelling;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Locale {
    En,
    Fr,
    Mg,
}

impl Locale {
    pub fn from_language(language: Option<&str>) -> Self {
        let language = language.unwrap_or("en").trim().to_ascii_lowercase();
        let primary = language.split(['-', '_']).next().unwrap_or("");

        match primary {
            "fr" | "fra" | "fre" => Self::Fr,
            "mg" | "mlg" => Self::Mg,
            _ => Self::En,
        }
    }

    pub fn raised_spelling(self) -> RaisedSpelling {
        match self {
            Self::En => RaisedSpelling::E,
            Self::Fr | Self::Mg => RaisedSpelling::I,
        }
    }

    pub fn key_prefix(self) -> &'static str {
        match self {
            Self::En => "Do is",
            Self::Fr => "Do est",
            Self::Mg => "Dô dia",
        }
    }
}
