use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TemplateField {
    Title,
    Author,
    Composer,
    Arranger,
    Key,
    Time,
    Bpm,
    Tempo,
    Meter,
    Language,
    Description,
    Page,
}

impl TemplateField {
    fn parse(name: &str) -> Option<Self> {
        match name {
            "title" => Some(Self::Title),
            "author" => Some(Self::Author),
            "composer" => Some(Self::Composer),
            "arranger" => Some(Self::Arranger),
            "key" => Some(Self::Key),
            "time" => Some(Self::Time),
            "bpm" => Some(Self::Bpm),
            "tempo" => Some(Self::Tempo),
            "meter" => Some(Self::Meter),
            "language" => Some(Self::Language),
            "description" => Some(Self::Description),
            "page" => Some(Self::Page),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum TemplatePart {
    Text(String),
    Field(TemplateField),
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Template {
    pub parts: Vec<TemplatePart>,
}

impl Template {
    pub fn new(parts: Vec<TemplatePart>) -> Self {
        Self { parts }
    }

    pub fn parse(source: &str) -> Result<Self, TemplateError> {
        let mut parts = Vec::new();
        let mut text = String::new();
        let mut rest = source;

        while let Some(start) = rest.find("{{") {
            text.push_str(&rest[..start]);
            rest = &rest[start + 2..];

            let Some(end) = rest.find("}}") else {
                return Err(TemplateError::Unclosed);
            };

            let name = rest[..end].trim();

            if name.is_empty() {
                return Err(TemplateError::Empty);
            }

            let field = TemplateField::parse(name)
                .ok_or_else(|| TemplateError::Unknown(name.to_string()))?;

            if !text.is_empty() {
                parts.push(TemplatePart::Text(std::mem::take(&mut text)));
            }

            parts.push(TemplatePart::Field(field));
            rest = &rest[end + 2..];
        }

        text.push_str(rest);

        if !text.is_empty() {
            parts.push(TemplatePart::Text(text));
        }

        Ok(Self { parts })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum TemplateError {
    #[error("unclosed template field")]
    Unclosed,
    #[error("empty template field")]
    Empty,
    #[error("unknown template field '{0}'")]
    Unknown(String),
}
