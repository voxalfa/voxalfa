use std::collections::HashMap;

use crate::{
    ast::{
        lyrics::{LyricKind, LyricOperatorKind, LyricSpecialChar},
        solfa::PulseAccent,
        symbols::{SymbolTree, VoiceId},
    },
    ir::lyrics::{LyricColumnIR, LyricStringIR},
    output::{
        FinalOutput,
        evaluator::{PlaybackParams, TimelineEvaluator},
        event::{EventAnchor, get_note_ticks},
        metrics::{DummyMeasurer, StringMetric},
        voice::{LyricMatch, NoteContext, VoiceLine},
    },
};

pub type LyricId = usize;
pub type LyricsMap<T> = HashMap<LyricId, T>;

#[derive(Debug)]
pub enum LyricEvent<'a> {
    UnderlineStart,
    UnderlineEnd,
    GroupStart,
    GroupEnd,
    Placeholder,
    Operator(LyricOperatorKind),
    Text(&'a str),
    SpecialChar(LyricSpecialChar),
    Span(usize),
}

pub trait LyricVisitor: Default {
    type Output: AsRef<str>;

    fn get_operator(operator: LyricOperatorKind) -> Option<char>;
    fn handle_event(&mut self, event: LyricEvent);
    fn into_output(self) -> Self::Output;
}

#[derive(Debug, Default)]
pub struct TextVisitor {
    buffer: String,
}

impl LyricVisitor for TextVisitor {
    type Output = String;

    fn get_operator(operator: LyricOperatorKind) -> Option<char> {
        match operator {
            LyricOperatorKind::Space => Some(' '),
            LyricOperatorKind::Concat => None,
            LyricOperatorKind::Newline => Some('\n'),
        }
    }

    fn handle_event(&mut self, event: LyricEvent) {
        match event {
            LyricEvent::Text(text) => self.buffer.push_str(text),
            LyricEvent::SpecialChar(ch) => self.buffer.push_str(&ch.to_string()),
            LyricEvent::Operator(op) if let Some(ch) = Self::get_operator(op) => {
                self.buffer.push(ch);
            }
            _ => {}
        }
    }

    fn into_output(self) -> Self::Output {
        self.buffer
    }
}

#[derive(Debug, Clone)]
pub struct LyricColumnMetrics<W> {
    pub sid: usize,
    pub pulse_start: bool,
    pub lyric_width: W,
    pub operator_width: W,
    pub operator_char: Option<char>,
    pub ratio: f32,
    pub col_id: usize,
    pub span: usize,
    pub factor: u8,
    pub accent: PulseAccent,
    pub operator: Option<LyricOperatorKind>,
}

#[derive(Debug)]
pub struct LyricsBuilderOutput<M, L> {
    pub lyrics_map: LyricsMap<L>,
    pub columns: Vec<LyricColumnMetrics<M>>,
}

pub struct LyricsBuilder<M: StringMetric> {
    measurer: Option<M>,
}

impl Default for LyricsBuilder<DummyMeasurer> {
    fn default() -> Self {
        Self { measurer: None }
    }
}

impl<M: StringMetric> LyricsBuilder<M> {
    pub fn new(measurer: M) -> Self {
        Self {
            measurer: Some(measurer),
        }
    }

    pub fn build_map<V: LyricVisitor>(
        self,
        output: &FinalOutput,
        max_factor: u8,
    ) -> LyricsBuilderOutput<M::Output, V::Output> {
        let tree = &output.symbols;
        let sub_sections = output.body.sections.iter().flat_map(|s| &s.items);

        let mut lyrics_map = HashMap::new();
        let mut columns = Vec::new();

        for section in sub_sections {
            let view_columns = section
                .views
                .iter()
                .flat_map(|v| v.durations.iter().enumerate().map(move |(i, d)| (i, *d, v)))
                .collect::<Vec<_>>();

            for line in &section.lyrics {
                let mut cursor = 0;

                for (index, column) in line.columns.iter().enumerate() {
                    let content = self.build_lyric_column::<V>(column, tree);

                    if let Some(measurer) = &self.measurer {
                        let span = column.span.max(1);
                        let lyric_width = measurer.measure_string(content.as_ref());
                        let operator = line.operators.get(index).map(|op| op.value);
                        let operator_char = operator.and_then(V::get_operator);

                        let operator_width = operator_char
                            .map(|op| measurer.measure_string(&op.to_string()))
                            .unwrap_or_default();

                        let ratio = view_columns[cursor..cursor + span]
                            .iter()
                            .map(|(_, d, v)| *d as f32 * max_factor as f32 / v.factor as f32)
                            .sum::<f32>();

                        let (col_id, _, view) = view_columns[cursor];

                        columns.push(LyricColumnMetrics {
                            sid: column.sid,
                            pulse_start: index == 0,
                            factor: view.factor,
                            accent: view.accent,
                            lyric_width,
                            operator_width,
                            operator_char,
                            ratio,
                            col_id,
                            span,
                            operator,
                        });
                    }

                    lyrics_map.insert(column.sid, content);

                    cursor += column.span;
                }
            }
        }

        LyricsBuilderOutput {
            lyrics_map,
            columns,
        }
    }

    fn build_lyric_column<V: LyricVisitor>(
        &self,
        column: &LyricColumnIR,
        tree: &SymbolTree,
    ) -> V::Output {
        let mut visitor = V::default();

        if column.placeholder {
            visitor.handle_event(LyricEvent::Placeholder);
        } else {
            let is_group = column.chunks.len() > 1;

            if is_group {
                visitor.handle_event(LyricEvent::GroupStart);
            }

            for (chunk_id, chunk) in column.chunks.iter().enumerate() {
                for primitive in &chunk.primitives {
                    if primitive.underline.left {
                        visitor.handle_event(LyricEvent::UnderlineStart);
                    }

                    match primitive.string {
                        LyricStringIR::Reference(id) => {
                            visitor.handle_event(LyricEvent::Text(tree.get_lyric_chunk(id)))
                        }
                        LyricStringIR::Special(ch) => {
                            visitor.handle_event(LyricEvent::SpecialChar(ch));
                        }
                    };

                    if primitive.underline.right {
                        visitor.handle_event(LyricEvent::UnderlineEnd);
                    }
                }

                if let Some(operator) = column.operators.get(chunk_id) {
                    visitor.handle_event(LyricEvent::Operator(*operator));
                }
            }

            if is_group {
                visitor.handle_event(LyricEvent::GroupEnd);
            }
        }

        visitor.handle_event(LyricEvent::Span(column.span));

        visitor.into_output()
    }
}

pub type Tick = usize;

#[derive(Debug, Clone, PartialEq)]
pub struct LyricToken {
    pub sid: usize,
    pub start: Tick,
    pub end: Tick,
    pub text: String,
    pub operator: Option<LyricOperatorKind>,
    pub kind: LyricKind,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct ResolvedLyrics {
    pub verses: Vec<String>,
    pub refrains: Vec<String>,
}

pub struct LyricsResolver {
    voice_id: VoiceId,
    lyrics_map: LyricsMap<String>,
}

impl LyricsResolver {
    pub fn new(voice_id: VoiceId, lyrics_map: LyricsMap<String>) -> Self {
        Self {
            voice_id,
            lyrics_map,
        }
    }

    pub fn process<V: LyricVisitor>(self, data: &FinalOutput) -> ResolvedLyrics {
        let verse_count = data
            .header
            .get_metadata(|m| &m.verses)
            .copied()
            .unwrap_or_default();

        if verse_count == 0 {
            return ResolvedLyrics::default();
        }

        let voice_line = data.build_voice_line(self.voice_id);

        let mut result = ResolvedLyrics {
            verses: Vec::with_capacity(verse_count),
            refrains: Vec::new(),
        };

        for verse in 1..=verse_count {
            let tokens = self.resolve_voice(verse, &voice_line);
            let (verse_text, refrains) = Self::split_tokens::<V>(&tokens);

            result.verses.push(verse_text);

            if verse == 1 {
                result.refrains = refrains;
            }
        }

        result
    }

    fn split_tokens<V: LyricVisitor>(tokens: &[LyricToken]) -> (String, Vec<String>) {
        let mut verse = String::new();
        let mut refrains = Vec::new();
        let mut start = 0;

        while start < tokens.len() {
            let is_refrain = tokens[start].kind.is_refrain();
            let mut end = start + 1;

            while end < tokens.len() && tokens[end].kind.is_refrain() == is_refrain {
                end += 1;
            }

            let mut buffer = String::new();

            for token in &tokens[start..end] {
                buffer.push_str(&token.text);

                if let Some(ch) = token.operator.and_then(V::get_operator) {
                    buffer.push(ch);
                }
            }

            if is_refrain {
                refrains.push(buffer.trim_end().to_string());
            } else {
                verse.push_str(&buffer);
            }

            start = end;
        }

        (verse.trim_end().to_string(), refrains)
    }

    fn resolve_voice(&self, verse: usize, voice_line: &VoiceLine) -> Vec<LyricToken> {
        let mut tokens = Vec::new();
        let mut evaluator = TimelineEvaluator::new(PlaybackParams::dummy());
        let mut tick = 0;

        while let Some(ctx) = voice_line.notes.get(evaluator.index()) {
            evaluator.handle_events(&voice_line.timeline, EventAnchor::Before);

            if evaluator.jump() {
                continue;
            }

            if !evaluator.is_waiting() {
                self.collect_note_tokens(ctx, verse, tick, &mut tokens);
            }

            evaluator.handle_events(&voice_line.timeline, EventAnchor::After);
            tick += get_note_ticks(ctx.column.duration, ctx.factor);

            if evaluator.done() {
                break;
            }

            if evaluator.jump() {
                if let Some(last) = tokens.last_mut() {
                    last.operator = Some(LyricOperatorKind::Newline);
                }

                continue;
            }

            evaluator.step();
        }

        tokens
    }

    fn collect_note_tokens(
        &self,
        ctx: &NoteContext,
        verse: usize,
        tick: Tick,
        tokens: &mut Vec<LyricToken>,
    ) {
        if ctx.column.is_empty() {
            return;
        }

        let Some(lyric) = ctx.lyrics.iter().find(|l| l.verse == verse) else {
            return;
        };

        let duration = get_note_ticks(ctx.column.duration, ctx.factor);
        let last_sid = tokens.last().map(|t| t.sid);

        if lyric.match_kind == LyricMatch::Extended
            || lyric.match_kind == LyricMatch::Implicit && last_sid == Some(lyric.sid)
        {
            if let Some(last) = tokens.last_mut() {
                last.end += duration;
            }

            return;
        }

        let Some(content) = self.lyrics_map.get(&lyric.sid) else {
            return;
        };

        if !content.is_empty() {
            tokens.push(LyricToken {
                sid: lyric.sid,
                start: tick,
                end: tick + duration,
                text: content.clone(),
                operator: lyric.operator,
                kind: lyric.kind,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::validation::Validator;

    fn resolve_voice(source: &str, voice: usize) -> String {
        let mut validator = Validator::init().unwrap();
        let output = validator.analyze(source);

        assert!(!output.has_error(), "{:?}", output.diagnostics);

        let builder = LyricsBuilder::default();
        let builder_output = builder.build_map::<TextVisitor>(&output, 0);

        LyricsResolver::new(voice, builder_output.lyrics_map)
            .process::<TextVisitor>(&output)
            .verses
            .join("\n")
    }

    #[test]
    fn test_single_voice_lyrics() {
        let source = r#"
[#] verses={1}

[$] key={C} | time={4,4} | voices={S,A,T,B}

---

[S] |d .d :- !m :f .s ||
[A] |d :- !m :f .s ||
[T] |d :- !m :f .s ||
[B] |d :- !m :f .s ||

[1] do,@2 mi\fa_so
"#;

        for voice in 0..4 {
            assert_eq!(resolve_voice(source, voice), "do, mi\nfaso");
        }
    }
}
