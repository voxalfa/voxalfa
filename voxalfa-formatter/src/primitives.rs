use voxalfa_core::data_types::{
    Barline, Dynamic, ExtendedTempo, Jump, Key, List, Mark, TimeSignature, TimedValue, Touch, Voice,
};

pub trait Formattable {
    fn format(&self, embedded: bool) -> String;

    fn is_spaced() -> bool {
        false
    }
}

impl Formattable for String {
    fn format(&self, _embedded: bool) -> String {
        let mut output = String::with_capacity(self.len());

        for ch in self.chars() {
            match ch {
                '\\' => output.push_str("\\\\"),
                '"' => output.push_str("\\\""),
                '\n' => output.push_str("\\n"),
                '\t' => output.push_str("\\t"),
                _ => output.push(ch),
            }
        }

        format!("\"{}\"", output)
    }
}

impl Formattable for usize {
    fn format(&self, embedded: bool) -> String {
        if embedded {
            self.to_string()
        } else {
            format!("{{{self}}}")
        }
    }
}

impl Formattable for f32 {
    fn format(&self, embedded: bool) -> String {
        if embedded {
            self.to_string()
        } else {
            format!("{{{self}}}")
        }
    }
}

impl Formattable for Key {
    fn format(&self, embedded: bool) -> String {
        if embedded {
            format!("{self}")
        } else {
            format!("{{{self}}}")
        }
    }
}

impl Formattable for TimeSignature {
    fn format(&self, _embedded: bool) -> String {
        format!("{{{},{}}}", self.top, self.bottom)
    }
}

impl Formattable for Voice {
    fn format(&self, embedded: bool) -> String {
        if embedded {
            format!("{self:?}")
        } else {
            format!("{{{self:?}}}")
        }
    }
}

impl Formattable for Dynamic {
    fn format(&self, embedded: bool) -> String {
        if embedded {
            self.to_string()
        } else {
            format!("{{{self}}}")
        }
    }
}

impl Formattable for Jump {
    fn format(&self, embedded: bool) -> String {
        if embedded {
            self.to_string()
        } else {
            format!("{{{self}}}")
        }
    }
}

impl Formattable for Mark {
    fn format(&self, embedded: bool) -> String {
        if embedded {
            self.to_string()
        } else {
            format!("{{{self}}}")
        }
    }
}

impl Formattable for bool {
    fn format(&self, embedded: bool) -> String {
        let s = if *self { "true" } else { "false" };

        if embedded {
            s.to_string()
        } else {
            format!("{{{s}}}")
        }
    }
}

impl Formattable for ExtendedTempo {
    fn format(&self, embedded: bool) -> String {
        if embedded {
            self.to_string()
        } else {
            format!("{{{self}}}")
        }
    }
}

impl Formattable for Touch {
    fn format(&self, embedded: bool) -> String {
        if embedded {
            self.to_string()
        } else {
            format!("{{{self}}}")
        }
    }
}

impl Formattable for Barline {
    fn format(&self, embedded: bool) -> String {
        if embedded {
            self.to_string()
        } else {
            format!("{{{self}}}")
        }
    }
}

impl<T: Formattable> Formattable for List<T> {
    fn format(&self, _embedded: bool) -> String {
        if self.len() > 1 {
            let separator = if T::is_spaced() { ", " } else { "," };

            let inner = self
                .iter()
                .map(|t| t.value.format(true))
                .collect::<Vec<_>>()
                .join(separator);

            format!("{{{inner}}}")
        } else {
            self[0].value.format(false) // list should always have one item
        }
    }
}

impl<T: Formattable> Formattable for TimedValue<T> {
    fn format(&self, embedded: bool) -> String {
        let inner = self.value.format(true);

        let value = if self.implicit {
            inner
        } else {
            match self.end {
                Some(end) => format!("{inner}:{}..{end}", self.start),
                None => format!("{inner}:{}", self.start),
            }
        };

        if embedded {
            value
        } else {
            format!("{{{value}}}")
        }
    }

    fn is_spaced() -> bool {
        true
    }
}
