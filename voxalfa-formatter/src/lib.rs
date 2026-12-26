mod directive;
mod injection;
mod lyrics;
mod primitives;
mod types;

#[cfg(test)]
mod tests;

use std::{
    collections::HashMap,
    io::{self, Write},
};

pub use injection::Injection;
pub use primitives::Formattable;

use voxalfa_core::{
    ast::{
        directives::{SLOT_EXT, SLOT_REST, SLOT_TOKEN},
        header::HeaderMetadata,
        lyrics::{LyricKind, LyricOperatorKind},
        params::{InitialParams, SectionParams, SubSectionParams},
        symbols::{Comment, SymbolRef},
    },
    ir::{
        PulseView, SubSectionIr,
        lyrics::LyricLineIr,
        solfa::{NoteKind, PulseIr, SolfaLineIr},
    },
    output::{FinalOutput, PulseMetrics},
    ts_utils::range::RangeUtil,
};

use crate::{
    directive::{SUB_DIRECTIVES, format_directive},
    lyrics::FormatterLyric,
    types::{Assignment, LineRank, PartialLine},
};

const MIN_COLUMN_WIDTH: usize = 5;

#[derive(Debug)]
pub struct Formatter<'a> {
    col_width: usize,
    col_factor: usize,
    source: &'a FinalOutput,
    partials: Vec<PartialLine>,
    mergable_lines: Vec<usize>,
    current_scope: usize,
    scope_bounds: Vec<usize>,
    lyrics_map: HashMap<usize, FormatterLyric>,
    include_slots: bool,
    injection: Injection,
}

impl<'a> Formatter<'a> {
    pub fn new(source: &'a FinalOutput) -> Self {
        let PulseMetrics { max_factor, .. } = source.resolve_pulse_metrics();
        let lyrics_map = lyrics::build(source);

        Self {
            col_width: MIN_COLUMN_WIDTH,
            col_factor: max_factor as usize,
            partials: Vec::new(),
            mergable_lines: Vec::new(),
            scope_bounds: Vec::new(),
            current_scope: 0,
            include_slots: false,
            injection: Injection::default(),
            lyrics_map: lyrics_map.map,
            source,
        }
    }

    pub fn format<W: Write>(mut self, writer: &mut W) -> io::Result<()> {
        let header = &self.source.header;

        self.process_metadata(&header.metadata);
        self.append_metadata();
        self.proces_initial_params(&header.params);
        self.push_delimiter();
        self.process_body();
        self.process_comments();

        self.finalize(writer)
    }

    pub fn format_to_string(self) -> io::Result<String> {
        let mut buffer = Vec::new();

        self.format(&mut buffer)?;

        String::from_utf8(buffer)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
    }

    pub fn inject(mut self, injection: Injection) -> io::Result<String> {
        self.include_slots = injection.slots;
        self.injection = injection;
        self.format_to_string()
    }

    fn finalize<W: Write>(mut self, writer: &mut W) -> io::Result<()> {
        self.partials.sort();

        let mut lines = self.partials.into_iter().peekable();

        while let Some(line) = lines.next() {
            writer.write_all(line.content.as_bytes())?;

            if let Some(next) = lines.peek() {
                if next.rank != line.rank {
                    writer.write_all(b"\n\n")?;
                } else {
                    match next.line_id.saturating_sub(line.line_id) {
                        0 => {} // Same line
                        1 => writer.write_all(b"\n")?,
                        _ => writer.write_all(b"\n\n")?,
                    }
                }
            }
        }

        writer.write_all(b"\n")?;

        Ok(())
    }

    fn process_body(&mut self) {
        for (section_id, section) in self.source.body.sections.iter().enumerate() {
            self.proces_section_params(&section.params);

            for sub_section in &section.items {
                self.process_local_params(&sub_section.params);

                for solfa in &sub_section.solfa {
                    self.process_solfa(solfa);
                }

                if self.include_slots {
                    self.mark_lyrics_slots(sub_section);
                }

                for (lyrics_id, lyrics) in sub_section.lyrics.iter().enumerate() {
                    let verse = lyrics_id + 1;
                    let is_last_section = section_id == self.source.body.sections.len() - 1;

                    self.process_lyrics(&sub_section.views, lyrics, verse, is_last_section);
                }

                self.push_delimiter();
            }
        }
    }

    fn process_metadata(&mut self, meta: &HeaderMetadata) {
        self.add_assignment(Assignment::Metadata, "title", meta.title.as_ref());
        self.add_assignment(Assignment::Metadata, "author", meta.author.as_ref());
        self.add_assignment(Assignment::Metadata, "composer", meta.composer.as_ref());
        self.add_assignment(Assignment::Metadata, "verses", meta.verses.as_ref());
        self.add_assignment(Assignment::Metadata, "meter", meta.meter.as_ref());
        self.add_assignment(
            Assignment::Metadata,
            "description",
            meta.description.as_ref(),
        );
        self.add_assignment(Assignment::Metadata, "release", meta.release.as_ref());
        self.add_assignment(Assignment::Metadata, "language", meta.language.as_ref());
        self.add_assignment(Assignment::Metadata, "tags", meta.tags.as_ref());
    }

    fn append_metadata(&mut self) {
        let missing: Vec<_> = self
            .injection
            .metadata
            .iter()
            .filter(|(key, _)| self.source.symbols.get_key_definition(key).is_none())
            .cloned()
            .collect();

        for (key, value) in missing {
            let line_id = self
                .partials
                .last()
                .map(|line| line.line_id + 1)
                .unwrap_or_default();

            self.push_line(LineRank::Metadata, line_id, format!("[#] {key}={value}"));
        }
    }

    fn proces_section_params(&mut self, params: &SectionParams) {
        let kind = Assignment::SectionParams;

        self.add_assignment(kind, "ending", params.ending.as_ref());
        self.add_assignment(kind, "mark", params.mark.as_ref());
        self.add_assignment(kind, "key", params.key.as_ref());
        self.add_assignment(kind, "time", params.time.as_ref());
        self.add_assignment(kind, "voices", params.voices.as_ref());
        self.add_assignment(kind, "tempo", params.tempo.as_ref());
        self.add_assignment(kind, "touches", params.touches.as_ref());
        self.add_assignment(kind, "jump", params.jump.as_ref());
        self.add_assignment(kind, "barline", params.barline.as_ref());
        self.add_assignment(kind, "repeat", params.repeat.as_ref());
    }

    fn proces_initial_params(&mut self, params: &InitialParams) {
        let kind = Assignment::InitialParams;

        self.add_assignment(kind, "key", params.key.as_ref());
        self.add_assignment(kind, "time", params.time.as_ref());
        self.add_assignment(kind, "tempo", params.tempo.as_ref());
        self.add_assignment(kind, "voices", params.voices.as_ref());
    }

    fn process_local_params(&mut self, params: &SubSectionParams) {
        let kind = Assignment::SectionParams;

        self.add_assignment(kind, "bridge", params.bridge.as_ref());
        self.add_assignment(kind, "dynamics", params.dynamics.as_ref());
        self.add_assignment(kind, "unison", params.unison.as_ref());
    }

    fn process_solfa(&mut self, solfa: &SolfaLineIr) {
        let scope = self.source.symbols.get_scope(solfa.sid);
        let line_id = scope.range.start_point.row;
        let pulse_width = self.col_width * self.col_factor;

        let mut buffer = if solfa.unison {
            "[+] ".to_string()
        } else {
            format!("[{:?}] ", solfa.voices[0].role)
        };

        for pulse in &solfa.pulses {
            let pulse_str = self.format_pulse(pulse);
            let stretched = format!("{pulse_str:<pulse_width$}");
            buffer.push_str(&stretched);
        }

        buffer.push_str("||");

        self.push_line(LineRank::Solfa, line_id, buffer);
    }

    fn format_pulse(&mut self, pulse: &PulseIr) -> String {
        let mut buffer = String::new();
        let mut clock = 0;
        let accent = pulse.accent.to_string();

        if pulse.expanded {
            return accent;
        }

        for (step, column) in pulse.columns.iter().enumerate() {
            let lead = match (step, clock, pulse.factor) {
                (0, _, _) => &accent,
                (1, 1, 2) | (_, 2, 4) => ".",
                (1, 3, 4) => ".,",
                (_, 1, 4) | (_, 3, 4) => ",",
                _ if step == clock => ",", // n-uplets
                _ => "",
            };

            if lead.len() > 1 {
                buffer.pop();
            }

            let prefix_str = if column.underline.left { "`" } else { "" };
            let suffix_str = if column.underline.right { "`" } else { "" };
            let column_str = self.format_note(&column.note);

            let note = format!("{lead}{prefix_str}{column_str}{suffix_str}");
            let top = self.col_width * column.duration as usize * self.col_factor;
            let total_width = top / pulse.factor as usize;

            let stretched = format!("{note:<total_width$}");

            buffer.push_str(&stretched);

            clock += column.duration as usize;
        }

        buffer
    }

    fn format_note(&self, note: &NoteKind) -> String {
        match note {
            NoteKind::Note(note) => {
                let suffix = match note.octave {
                    n if n < 0 => n.to_string(),
                    n if n > 0 => format!("+{n}"),
                    _ => "".to_string(),
                };

                format!("{}{suffix}", note.text())
            }
            NoteKind::ProlongedNote => "-".to_string(),
            NoteKind::EmptyNote => String::new(),
        }
    }

    fn mark_lyrics_slots(&mut self, sub_section: &SubSectionIr) {
        let mut pattern = String::new();
        let mut slurs = vec![false; sub_section.solfa.len()];
        let line_id = self.partials.last().map(|p| p.line_id).unwrap_or_default();

        for (pulse_id, view) in sub_section.views.iter().enumerate() {
            for slot in 0..view.slot_count() {
                let mut all_empty = true;
                let mut all_extended = true;

                for (voice_id, line) in sub_section.solfa.iter().enumerate() {
                    let Some(pulse) = line.pulses.get(pulse_id) else {
                        continue;
                    };

                    for column in view.get_column(slot, pulse) {
                        if column.underline.left {
                            slurs[voice_id] = true;
                        }

                        all_empty &= matches!(column.note, NoteKind::EmptyNote);
                        all_extended &= matches!(column.note, NoteKind::ProlongedNote);

                        if !column.underline.left && slurs[voice_id] {
                            all_extended = true;
                        }

                        if column.underline.right {
                            slurs[voice_id] = false;
                        }
                    }
                }

                if all_empty {
                    pattern.push(SLOT_REST);
                } else if all_extended {
                    pattern.push(SLOT_EXT);
                } else {
                    pattern.push(SLOT_TOKEN);
                }
            }
        }

        let buffer = format!(";; @slots pattern=\"{pattern}\"");

        self.push_line(LineRank::LyricsAnnotation, line_id, buffer);
    }

    fn process_lyrics(
        &mut self,
        views: &[PulseView],
        line: &LyricLineIr,
        verse: usize,
        is_last_section: bool,
    ) {
        let mut buffer = match line.kind {
            LyricKind::Refrain => "[*] ".to_string(),
            LyricKind::Shared => "[0] ".to_string(),
            LyricKind::Verse => format!("[{verse}] "),
        };

        let mut view_id = 0;
        let mut view_offset = 0;
        let mut slot_start = 0;
        let mut cursor = 0;
        let mut needs_space = false;

        let scope = self.source.symbols.get_scope(line.sid);
        let line_id = scope.range.start_point.row;
        let last_lyric_id = line.columns.len() - 1;
        let rank = LineRank::Lyrics;

        for (lyric_id, lyric_col) in line.columns.iter().enumerate() {
            let lyric_entry = &self.lyrics_map[&lyric_col.sid];
            let lyric_width = lyric_entry.width;
            let operator = line.operators.get(lyric_id);

            let mut span_value = lyric_col.span;
            let mut width = 0;

            while span_value != 0 {
                let view = &views[view_id];
                let widths = view.resolve_widths(self.col_width, self.col_factor);

                width += widths[view_offset];
                view_offset += 1;
                span_value -= 1;

                if view_offset >= widths.len() {
                    width += self.col_width * self.col_factor - widths.iter().sum::<usize>();
                    view_id += 1;
                    view_offset = 0;
                }
            }

            let filler = match operator.map(|op| op.value) {
                Some(LyricOperatorKind::Concat) => "_",
                Some(LyricOperatorKind::Newline) => "\\",
                _ => "",
            };

            let slot_end = slot_start + width;
            let content = lyric_width + filler.len();
            let trailing = lyric_id < last_lyric_id && filler.is_empty();
            let aligned_width = if trailing { content + 1 } else { content };
            let min_start = if needs_space { cursor + 1 } else { cursor };

            let right_start = slot_end.saturating_sub(aligned_width);
            let can_steal = aligned_width > width && right_start >= min_start;
            let desired = if can_steal { right_start } else { slot_start };
            let start = desired.max(min_start);

            buffer.push_str(&" ".repeat(start - cursor));
            buffer.push_str(&lyric_entry.content);
            buffer.push_str(filler);

            cursor = start + content;
            slot_start = slot_end;
            needs_space = filler.is_empty();

            if lyric_id == last_lyric_id {
                if !is_last_section {
                    buffer.push_str(&" ".repeat(slot_end.saturating_sub(cursor)));
                }

                if line.anchor {
                    if needs_space && !buffer.ends_with(' ') {
                        buffer.push(' ');
                    }

                    buffer.push_str("@@");
                }
            }
        }

        self.push_line(rank, line_id, buffer);
    }

    fn process_comments(&mut self) {
        let directives = self
            .source
            .symbols
            .get_comments()
            .iter()
            .filter(|comment| comment.value.starts_with(";;"));

        for directive in directives {
            self.push_comment(directive);
        }

        let comments = self
            .source
            .symbols
            .get_comments()
            .iter()
            .filter(|comment| !comment.value.starts_with(";;"));

        for comment in comments {
            self.push_comment(comment);
        }
    }

    fn push_comment(&mut self, comment: &Comment) {
        let (line_id, scope, rank) = self.resolve_comment_position(comment);
        let trimmed = comment.value.trim_end();

        let content = if self.mergable_lines.contains(&line_id) {
            format!(" {trimmed}")
        } else {
            format_directive(trimmed).unwrap_or_else(|| trimmed.to_string())
        };

        self.partials.push(PartialLine {
            index: self.partials.len(),
            scope,
            rank,
            line_id,
            content,
        });
    }

    fn resolve_comment_position(&self, comment: &Comment) -> (usize, usize, LineRank) {
        let line_id = self.source.symbols.get_symbol_range(comment.sid).line();

        let is_slots_annotation = comment.value.starts_with(";; @slots ");

        if comment.value.starts_with(";;") || is_slots_annotation {
            let scope = self.scope_bounds.partition_point(|&line| line <= line_id);

            let rank = if is_slots_annotation {
                LineRank::LyricsAnnotation
            } else if SUB_DIRECTIVES
                .iter()
                .any(|directive| comment.value.contains(directive))
            {
                LineRank::SubDirective
            } else {
                LineRank::TopDirective
            };

            return (line_id, scope, rank);
        }

        let nearest = self.partials.iter().min_by_key(|p| {
            if p.line_id == line_id {
                (0, 0) // Priority 0: exact inline match
            } else if p.line_id > line_id {
                (1, p.line_id - line_id) // priority 1: closest line after comment
            } else {
                (2, line_id - p.line_id) // priority 2: closest line before comment (EOF fallback)
            }
        });

        nearest
            .map(|p| (line_id, p.scope, p.rank))
            .unwrap_or_default()
    }

    fn add_assignment<F: Formattable>(
        &mut self,
        kind: Assignment,
        key: &str,
        symbol_ref: Option<&SymbolRef<F>>,
    ) {
        let Some(symbol) = symbol_ref else { return };

        let injected = if matches!(kind, Assignment::Metadata) {
            self.injection.get_metadata(key)
        } else {
            None
        };

        let value = injected
            .map(str::to_string)
            .unwrap_or_else(|| symbol.value.format(false));
        let value_symbol = self.source.symbols.get_symbol(symbol.sid);
        let scope = self.source.symbols.get_scope(value_symbol.scope);
        let line_id = scope.range.start_point.row;

        let merge = self
            .partials
            .last()
            .is_some_and(|line| line.line_id == line_id && line.rank == kind.rank());

        let content = if merge {
            format!(" | {key}={value}")
        } else {
            format!("[{}] {key}={value}", kind.prefix())
        };

        self.push_line(kind.rank(), line_id, content);
    }

    fn push_line(&mut self, rank: LineRank, line_id: usize, content: String) {
        self.partials.push(PartialLine {
            scope: self.current_scope,
            index: self.partials.len(),
            rank,
            line_id,
            content,
        });

        self.mergable_lines.push(line_id);
    }

    fn push_delimiter(&mut self) {
        let delimiters = self.source.symbols.get_delimiters();

        if let Some(delimiter) = delimiters.get(self.current_scope) {
            self.partials.push(PartialLine {
                scope: self.current_scope,
                rank: LineRank::Delimiter,
                line_id: delimiter.range.line(),
                content: delimiter.kind.to_string(),
                index: self.partials.len(),
            });

            self.scope_bounds.push(delimiter.range.line());
            self.current_scope += 1;
        }
    }
}
