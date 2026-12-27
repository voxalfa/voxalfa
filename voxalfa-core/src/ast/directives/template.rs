use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TemplateField {
    Title,
    Author,
    Composer,
    Arranger,
    Key,
    Time,
    Tempo,
    Meter,
    Language,
    Description,
    Page,
    Verse,
    Refrain,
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
            "tempo" => Some(Self::Tempo),
            "meter" => Some(Self::Meter),
            "language" => Some(Self::Language),
            "description" => Some(Self::Description),
            "page" => Some(Self::Page),
            "verse" => Some(Self::Verse),
            "refrain" => Some(Self::Refrain),
            _ => None,
        }
    }

    pub fn is_list(self) -> bool {
        matches!(self, Self::Author | Self::Composer | Self::Arranger)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum TemplatePart {
    Text(String),
    Field {
        field: TemplateField,
        index: Option<usize>,
    },
}

impl TemplatePart {
    pub fn field(field: TemplateField) -> Self {
        Self::Field { field, index: None }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Template {
    pub parts: Vec<TemplatePart>,
}

impl Template {
    pub fn new(parts: Vec<TemplatePart>) -> Self {
        Self { parts }
    }

    pub fn uses_lyrics(&self) -> bool {
        self.parts.iter().any(|part| {
            matches!(
                part,
                TemplatePart::Field {
                    field: TemplateField::Verse | TemplateField::Refrain,
                    ..
                }
            )
        })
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

            let (name, index) = match name.split_once(':') {
                Some((name, index)) => (name.trim(), Some(index.trim())),
                None => (name, None),
            };

            let index = match index {
                Some("") => return Err(TemplateError::EmptyIndex),
                Some(index) => Some(
                    index
                        .parse::<usize>()
                        .map_err(|_| TemplateError::InvalidIndex(index.to_string()))?,
                ),
                None => None,
            };

            let field = TemplateField::parse(name)
                .ok_or_else(|| TemplateError::Unknown(name.to_string()))?;

            if index.is_some()
                && !field.is_list()
                && !matches!(field, TemplateField::Verse | TemplateField::Refrain)
            {
                return Err(TemplateError::NotIndexable(name.to_string()));
            }

            if !text.is_empty() {
                parts.push(TemplatePart::Text(std::mem::take(&mut text)));
            }

            parts.push(TemplatePart::Field { field, index });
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
    #[error("empty template index")]
    EmptyIndex,
    #[error("invalid template index '{0}'")]
    InvalidIndex(String),
    #[error("template field '{0}' does not support indexing")]
    NotIndexable(String),
    #[error("unknown template field '{0}'")]
    Unknown(String),
}
