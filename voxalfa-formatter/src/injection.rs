use crate::primitives::Formattable;

#[derive(Debug, Default, Clone)]
pub struct Injection {
    pub(crate) slots: bool,
    pub(crate) metadata: Vec<(String, String)>,
}

impl Injection {
    pub fn slots() -> Self {
        Self {
            slots: true,
            metadata: Vec::new(),
        }
    }

    pub fn metadata(mut self, key: impl Into<String>, value: impl Formattable) -> Self {
        self.metadata.push((key.into(), value.format(false)));
        self
    }

    pub fn get_metadata(&self, key: &str) -> Option<&str> {
        self.metadata
            .iter()
            .find(|(injected_key, _)| injected_key == key)
            .map(|(_, value)| value.as_str())
    }
}
