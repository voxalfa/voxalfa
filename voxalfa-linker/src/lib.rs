pub mod error;
pub mod types;

pub use error::{Error, LinkError, LinkErrorKind, Result};
pub use types::{Operator, SLOT_EXT, SLOT_REST, SLOT_TOKEN, Token, TokenizerOutput, Verse};

use types::{Slot, UnderfitLine};

const SLOTS_DIRECTIVE: &str = ";; @slots";
const PATTERN_PREFIX: &str = "pattern=\"";

#[derive(Debug)]
enum OutputItem {
    Raw(String),
    Slots {
        lines: Vec<Option<String>>,
        placeholder: String,
    },
}

#[derive(Debug)]
pub struct Linker<'a> {
    source: &'a str,
    lines: Vec<&'a str>,
    verses: Vec<Vec<Token>>,
    cursors: Vec<usize>,
    items: Vec<OutputItem>,
}

impl<'a> Linker<'a> {
    pub fn new(source: &'a str, tokenizer: &'a TokenizerOutput) -> Self {
        let verses = tokenizer
            .verses
            .iter()
            .map(|verse| {
                let mut tokens = verse.tokens.clone();

                if let Some(meter) = &tokenizer.meter {
                    apply_meter(&mut tokens, meter);
                }

                tokens
            })
            .collect();

        Self {
            source,
            lines: source.lines().collect(),
            verses,
            cursors: vec![0; tokenizer.verses.len()],
            items: Vec::new(),
        }
    }

    pub fn link(mut self) -> Result<(String, Vec<LinkErrorKind>)> {
        let mut errors = Vec::new();
        let mut failed = vec![false; self.verses.len()];

        for line_id in 0..self.lines.len() {
            self.process_line(line_id, &mut errors, &mut failed)?;
        }

        for (verse_id, tokens) in self.verses.iter().enumerate() {
            if failed[verse_id] {
                continue;
            }

            let extra = tokens.len().saturating_sub(self.cursors[verse_id]);

            if extra > 0 {
                failed[verse_id..].fill(true);
                errors.push(LinkErrorKind::Overfit {
                    verse: verse_id + 1,
                    extra,
                });
                break;
            }
        }

        if !self.verses.is_empty() && failed.iter().all(|&failed| failed) {
            let partial = render_items(&self.items, &failed, false);
            return Err(Error::Link(LinkError::new(errors, partial)));
        }

        let mut content = render_items(&self.items, &failed, true);

        if !self.source.is_empty() && !self.source.ends_with('\n') {
            content.pop();
        }

        Ok((content, errors))
    }

    fn process_line(
        &mut self,
        line_id: usize,
        errors: &mut Vec<LinkErrorKind>,
        failed: &mut [bool],
    ) -> Result<()> {
        let line = self.lines[line_id];

        let Some(parsed) = parse_slots(line) else {
            self.items.push(OutputItem::Raw(line.to_string()));
            return Ok(());
        };

        let slots = parsed.map_err(|kind| self.line_error(line, kind, failed))?;

        let is_last_section = self.is_last_section(line_id);
        let placeholder = finalize_segment("~ ".repeat(slots.len()), is_last_section);
        let mut lines = vec![None; self.verses.len()];

        for verse_id in 0..self.verses.len() {
            if failed[verse_id] {
                continue;
            }

            let (line, error) = self.process_verse(verse_id, &slots, is_last_section, &placeholder);

            lines[verse_id] = Some(line);

            if let Some(error) = error {
                failed[verse_id..].fill(true);
                errors.push(error);
                break;
            }
        }

        self.items.push(OutputItem::Slots { lines, placeholder });

        Ok(())
    }

    fn is_last_section(&self, line_id: usize) -> bool {
        !self.lines[line_id + 1..]
            .iter()
            .any(|line| matches!(line.trim(), "--" | "=="))
    }

    fn line_error(&mut self, line: &str, kind: LinkErrorKind, failed: &[bool]) -> Error {
        self.items.push(OutputItem::Raw(line.to_string()));
        Error::Link(LinkError::new(
            vec![kind],
            render_items(&self.items, failed, false),
        ))
    }

    fn process_verse(
        &mut self,
        verse_id: usize,
        slots: &[Slot],
        is_last_section: bool,
        placeholder: &str,
    ) -> (String, Option<LinkErrorKind>) {
        match self.link_slots(slots, verse_id) {
            Ok(segment) => {
                let content = finalize_segment(segment, is_last_section);
                let line = format!("[{}] {content}", verse_id + 1);

                (line, None)
            }
            Err(underfit) => {
                let content = if underfit.content.is_empty() {
                    placeholder
                } else {
                    &underfit.content
                };

                let line = format!("[{}] {content}", verse_id + 1);

                let error = LinkErrorKind::Underfit {
                    verse: verse_id + 1,
                    missing: underfit.missing,
                };

                (line, Some(error))
            }
        }
    }

    fn link_slots(
        &mut self,
        slots: &[Slot],
        verse_id: usize,
    ) -> std::result::Result<String, UnderfitLine> {
        let tokens = &self.verses[verse_id];
        let cursor = &mut self.cursors[verse_id];

        let mut content = String::new();
        let mut missing = slots.iter().filter(|&slot| *slot == Slot::Token).count();
        let mut slot_id = 0;

        while slot_id < slots.len() {
            let span = 1 + slots[slot_id + 1..]
                .iter()
                .take_while(|&&slot| slot == Slot::Ext)
                .count();
            let suffix = (span > 1).then(|| format!("@{span}"));

            match slots[slot_id] {
                Slot::Token => {
                    let Some(token) = tokens.get(*cursor) else {
                        return Err(UnderfitLine {
                            content: content.trim_end().to_string(),
                            missing,
                        });
                    };

                    missing -= 1;
                    *cursor += 1;
                    content.push_str(&token.format());

                    if let Some(suffix) = &suffix {
                        content.push_str(suffix);
                    }

                    if let Some(operator) = token.operator {
                        content.push(operator.as_char());
                    }
                }
                Slot::Rest => {
                    content.push(SLOT_REST);

                    if let Some(suffix) = &suffix {
                        content.push_str(suffix);
                    }

                    content.push(' ');
                }
                Slot::Ext => {}
            }

            slot_id += span;
        }

        Ok(content)
    }
}

fn parse_slots(line: &str) -> Option<std::result::Result<Vec<Slot>, LinkErrorKind>> {
    let rest = line.trim_start().strip_prefix(SLOTS_DIRECTIVE)?;

    if !rest.is_empty() && !rest.starts_with(char::is_whitespace) {
        return None;
    }

    let pattern = rest
        .trim()
        .strip_prefix(PATTERN_PREFIX)
        .and_then(|value| value.strip_suffix('"'));

    let Some(pattern) = pattern else {
        return Some(Err(LinkErrorKind::UnknownSlot {
            slot: rest.trim().to_string(),
        }));
    };

    Some(
        pattern
            .chars()
            .filter(|ch| !ch.is_whitespace())
            .map(Slot::try_from)
            .collect::<std::result::Result<Vec<_>, _>>()
            .map_err(|slot| LinkErrorKind::UnknownSlot { slot }),
    )
}

fn finalize_segment(mut segment: String, is_last_section: bool) -> String {
    if is_last_section {
        segment.truncate(segment.trim_end().len());
    } else if !segment.is_empty() {
        if !segment.ends_with([' ', '_', '\\']) {
            segment.push(' ');
        }

        segment.push_str("@@");
    }

    segment
}

fn render_items(items: &[OutputItem], failed: &[bool], use_placeholders: bool) -> String {
    let mut output = String::new();
    let first_failed = failed.iter().position(|&failed| failed);

    for item in items {
        match item {
            OutputItem::Raw(line) => {
                output.push_str(line);
                output.push('\n');
            }
            OutputItem::Slots { lines, placeholder } => {
                for (verse_id, line) in lines.iter().enumerate() {
                    if use_placeholders && failed[verse_id] {
                        output.push_str(&format!("[{}] {placeholder}\n", verse_id + 1));
                    } else if first_failed.is_none_or(|failed_id| verse_id <= failed_id)
                        && let Some(line) = line
                    {
                        output.push_str(line);
                        output.push('\n');
                    }
                }
            }
        }
    }

    output
}

fn apply_meter(tokens: &mut [Token], meter: &[usize]) {
    if meter.is_empty() || meter.iter().sum::<usize>() != tokens.len() {
        return;
    }

    let mut remaining = tokens;

    for (line_index, &count) in meter.iter().enumerate() {
        let (line, tail) = remaining.split_at_mut(count);
        let (head, last) = line.split_at_mut(count - 1);

        for token in head {
            if token.operator == Some(Operator::Newline) {
                token.operator = Some(Operator::Space);
            }
        }

        last[0].operator = (line_index + 1 < meter.len()).then_some(Operator::Newline);
        remaining = tail;
    }
}

#[cfg(test)]
mod tests {
    use super::{types::*, *};

    fn token(parts: &[&str], operator: Option<Operator>) -> Token {
        Token {
            parts: parts.iter().map(|part| part.to_string()).collect(),
            operator,
        }
    }

    fn verse(tokens: Vec<Token>) -> Verse {
        Verse { tokens }
    }

    fn output(verses: Vec<Verse>) -> TokenizerOutput {
        TokenizerOutput {
            verses,
            meter: None,
        }
    }

    fn slots(values: &[Slot]) -> Vec<Slot> {
        values.to_vec()
    }

    #[test]
    fn test_link_with_spans() {
        let slots = slots(&[
            Slot::Token,
            Slot::Token,
            Slot::Ext,
            Slot::Rest,
            Slot::Ext,
            Slot::Token,
        ]);

        let tokenizer_output = output(vec![verse(vec![
            token(&["Hel"], Some(Operator::Concat)),
            token(&["lo"], Some(Operator::Space)),
            token(&["world"], Some(Operator::Newline)),
        ])]);

        let mut linker = Linker::new("", &tokenizer_output);
        let content = linker.link_slots(&slots, 0).unwrap();

        assert_eq!(linker.cursors[0], 3);
        assert_eq!(content, "Hel_lo@2 ~@2 world\\");
    }

    #[test]
    fn test_group_parts() {
        let slots = slots(&[Slot::Token]);
        let tokenizer_output = output(vec![verse(vec![token(&["An", "dria", "na"], None)])]);
        let mut linker = Linker::new("", &tokenizer_output);
        let content = linker.link_slots(&slots, 0).unwrap();

        assert_eq!(content, "(An dria na)");
    }

    #[test]
    fn test_underfit() {
        let slots = slots(&[Slot::Token, Slot::Token, Slot::Token]);
        let tokenizer_output = output(vec![verse(vec![token(&["one"], Some(Operator::Space))])]);
        let mut linker = Linker::new("", &tokenizer_output);
        let underfit = linker.link_slots(&slots, 0).unwrap_err();

        assert_eq!(underfit.content, "one");
        assert_eq!(underfit.missing, 2);
    }

    #[test]
    fn test_overfit() {
        let content = ";; @slots pattern=\"$\"\n";
        let tokenizer_output = output(vec![verse(vec![
            token(&["one"], Some(Operator::Space)),
            token(&["two"], None),
        ])]);

        let error = Linker::new(content, &tokenizer_output).link().unwrap_err();

        assert_eq!(error.partial(), Some("[1] one\n"));
        assert_eq!(error.to_string(), "verse 1: 1 extra token(s)");
    }

    #[test]
    fn test_stream_slots() {
        let content = "\
[S] |d :r ||
;; @slots pattern=\"$$\"

--

[S] |m :f ||
;; @slots pattern=\"$$\"
";
        let tokenizer_output = output(vec![verse(vec![
            token(&["a"], Some(Operator::Space)),
            token(&["b"], Some(Operator::Space)),
            token(&["c"], Some(Operator::Space)),
            token(&["d"], None),
        ])]);

        let (linked, _) = Linker::new(content, &tokenizer_output).link().unwrap();

        assert_eq!(
            linked,
            "\
[S] |d :r ||
[1] a b @@

--

[S] |m :f ||
[1] c d
"
        );
    }

    #[test]
    fn test_multiple_verses() {
        let content = "[S] |d :r !m :f ||\n;; @slots pattern=\"$$~$\"\n";

        let tokenizer_output = output(vec![
            verse(vec![
                token(&["do"], Some(Operator::Space)),
                token(&["re"], Some(Operator::Space)),
                token(&["mi"], None),
            ]),
            verse(vec![
                token(&["one"], Some(Operator::Space)),
                token(&["two"], Some(Operator::Space)),
                token(&["three"], None),
            ]),
        ]);

        let (linked, _) = Linker::new(content, &tokenizer_output).link().unwrap();

        assert_eq!(
            linked,
            "[S] |d :r !m :f ||\n[1] do re ~ mi\n[2] one two ~ three\n"
        );
    }

    #[test]
    fn test_underfit_placeholder() {
        let content = "[S] |d :r ||\n;; @slots pattern=\"$$\"\n";
        let tokenizer_output = output(vec![verse(vec![token(&["only"], Some(Operator::Space))])]);
        let error = Linker::new(content, &tokenizer_output).link().unwrap_err();

        assert_eq!(error.partial(), Some("[S] |d :r ||\n[1] only\n"));
        assert_eq!(error.to_string(), "verse 1: 1 token(s) missing");
    }

    #[test]
    fn test_all_verse_errors() {
        let content = ";; @slots pattern=\"$\"\n";
        let tokenizer_output = output(vec![
            verse(vec![
                token(&["one"], Some(Operator::Space)),
                token(&["two"], None),
            ]),
            verse(vec![
                token(&["red"], Some(Operator::Space)),
                token(&["blue"], None),
            ]),
        ]);

        let error = Linker::new(content, &tokenizer_output).link().unwrap_err();

        assert_eq!(error.partial(), Some("[1] one\n"));
        assert_eq!(error.to_string(), "verse 1: 1 extra token(s)");
    }
}
