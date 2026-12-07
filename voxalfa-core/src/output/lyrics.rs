use std::collections::HashMap;

use crate::{
    ast::{
        lyrics::{LyricOperatorKind, LyricSpecialChar},
        symbols::{SymbolTree, VoiceId},
    },
    ir::lyrics::{LyricColumnIR, LyricStringIR},
    output::{
        FinalOutput,
        evaluator::{PlaybackParams, TimelineEvaluator},
        event::{EventAnchor, get_note_ticks},
        metrics::{SpanWidth, StringMetric, Zero},
        voice::{LyricMatch, NoteContext, VoiceLine},
    },
};

pub type LyricId = usize;
pub type LyricsMap<W> = HashMap<LyricId, RenderedLyric<W>>;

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
    fn get_operator(operator: LyricOperatorKind) -> Option<char>;
    fn handle_event(&mut self, event: LyricEvent);
    fn into_string(self) -> String;

    fn peek(&self) -> Option<&str> {
        None
    }
}

#[derive(Debug, Default)]
pub struct TextVisitor {
    buffer: String,
}

impl LyricVisitor for TextVisitor {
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

    fn into_string(self) -> String {
        self.buffer
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct RenderedLyric<W> {
    pub content: String,
    pub width: W,
    pub layout_width: W,
    pub right_align: bool,
}

#[derive(Debug, Default)]
pub struct ReferenceColumn<W> {
    pub width: W,
    pub exact_width: W,
    pub extact_match: bool, // maps to an actual column width instead of an average width
}

#[derive(Debug)]
pub struct LyricsBuilderOutput<T> {
    pub ref_col: ReferenceColumn<T>,
    pub lyrics_map: LyricsMap<T>,
    pub underlines: HashMap<LyricId, Vec<T>>,
}

pub struct LyricsBuilder<M: StringMetric> {
    measurer: M,
    map: LyricsMap<M::Output>,
    ref_col: ReferenceColumn<M::Output>,
    underlines: HashMap<LyricId, Vec<M::Output>>,
}

impl<M: StringMetric> LyricsBuilder<M> {
    pub fn new(measurer: M) -> Self {
        Self {
            measurer,
            map: HashMap::new(),
            ref_col: ReferenceColumn::default(),
            underlines: HashMap::new(),
        }
    }

    pub fn build_map<V: LyricVisitor>(
        mut self,
        output: &FinalOutput,
        max_factor: u8,
    ) -> LyricsBuilderOutput<M::Output> {
        let tree = &output.symbols;
        let sub_sections = output.body.sections.iter().flat_map(|s| &s.items);

        let mut deferred = Vec::new();

        for section in sub_sections {
            let view_columns = section
                .views
                .iter()
                .flat_map(|v| {
                    v.durations
                        .iter()
                        .enumerate()
                        .map(|(i, d)| (i, *d, v.factor))
                })
                .collect::<Vec<_>>();

            for line in &section.lyrics {
                let mut cursor = 0;
                let mut prev: Option<(M::Output, f32)> = None;

                for (index, column) in line.columns.iter().enumerate() {
                    let next_operator = line.operators.get(index).map(|op| op.value);
                    let rendered = self.build_lyric_column::<V>(column, tree, next_operator);
                    let real_width = rendered.layout_width;
                    let span = column.span.max(1);

                    let ratio = view_columns[cursor..cursor + span]
                        .iter()
                        .map(|(_, d, f)| *d as f32 * max_factor as f32 / *f as f32)
                        .sum::<f32>();

                    let width = M::Output::get_average_width(real_width, ratio);
                    let (col_id, _, factor) = view_columns[cursor];
                    let exact_match = span == 1 && factor == max_factor;

                    if width > self.ref_col.exact_width {
                        self.ref_col.exact_width = width;
                        self.ref_col.extact_match = exact_match;
                    } else if width == self.ref_col.width && exact_match {
                        self.ref_col.extact_match = true;
                    }

                    if col_id == 0 && width > self.ref_col.width {
                        self.ref_col.width = width;
                    } else if M::post_process() {
                        let current = real_width.as_f32();
                        let own = current / ratio;

                        // allow lyrics to grow on the right for space optimization
                        let needed = match prev {
                            Some((prev_width, prev_ratio)) => {
                                let borrowed =
                                    (current + prev_width.as_f32()) / (prev_ratio + ratio);

                                M::Output::from_f32(borrowed.min(own))
                            }
                            None => M::Output::from_f32(own),
                        };

                        if needed > self.ref_col.width {
                            self.ref_col.width = needed;
                        }

                        deferred.push((width, column.sid));
                    }

                    self.map.insert(column.sid, rendered);
                    cursor += column.span;
                    prev = Some((real_width, ratio));
                }
            }
        }

        if M::post_process() {
            for (width, sid) in deferred {
                if width > self.ref_col.width
                    && let Some(lyric) = self.map.get_mut(&sid)
                {
                    lyric.right_align = true;
                }
            }
        }

        LyricsBuilderOutput {
            ref_col: self.ref_col,
            lyrics_map: self.map,
            underlines: self.underlines,
        }
    }

    fn build_lyric_column<V: LyricVisitor>(
        &mut self,
        column: &LyricColumnIR,
        tree: &SymbolTree,
        next_operator: Option<LyricOperatorKind>,
    ) -> RenderedLyric<M::Output> {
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
                        self.insert_underline(column.sid, &visitor);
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
                        self.insert_underline(column.sid, &visitor);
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

        let content = visitor.into_string();
        let suffix = next_operator.and_then(V::get_operator);
        let width = self.measurer.measure_string(&content);
        let layout_width = self.measurer.measure_layout(&content, suffix);

        RenderedLyric {
            content,
            width,
            layout_width,
            right_align: false,
        }
    }

    fn insert_underline<V: LyricVisitor>(&mut self, sid: usize, visitor: &V) {
        if let Some(buffer) = visitor.peek() {
            let offset = self.measurer.measure_string(buffer);
            let entry = self.underlines.entry(sid).or_default();

            entry.push(offset);
        }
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
}

pub struct LyricsResolver {
    voice_id: VoiceId,
    lyrics_map: LyricsMap<Zero>,
}

impl LyricsResolver {
    pub fn new(voice_id: VoiceId, lyrics_map: LyricsMap<Zero>) -> Self {
        Self {
            voice_id,
            lyrics_map,
        }
    }

    pub fn process<V: LyricVisitor>(self, data: &FinalOutput) -> Vec<String> {
        let verse_count = data
            .header
            .get_metadata(|m| &m.verses)
            .copied()
            .unwrap_or_default();

        if verse_count == 0 {
            return Vec::new();
        }

        let voice_line = data.build_voice_line(self.voice_id);
        let mut result = Vec::with_capacity(verse_count);

        for verse in 1..=verse_count {
            let tokens = self.resolve_voice(verse, &voice_line);
            let mut buffer = String::new();

            for token in tokens {
                buffer.push_str(&token.text);

                if let Some(ch) = token.operator.and_then(V::get_operator) {
                    buffer.push(ch);
                }
            }

            result.push(buffer);
        }

        result
    }

    fn resolve_voice(&self, verse: usize, voice_line: &VoiceLine) -> Vec<LyricToken> {
        let mut tokens = Vec::new();
        let mut evaluator = TimelineEvaluator::new(PlaybackParams::dummy());
        let mut tick = 0;

        while let Some(ctx) = voice_line.notes.get(evaluator.index()) {
            evaluator.handle_events(&voice_line.timeline, EventAnchor::Before);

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

        let Some(rendered) = self.lyrics_map.get(&lyric.sid) else {
            return;
        };

        if !rendered.content.is_empty() {
            tokens.push(LyricToken {
                sid: lyric.sid,
                start: tick,
                end: tick + duration,
                text: rendered.content.clone(),
                operator: lyric.operator,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{output::metrics::DummyMeasurer, validation::Validator};

    fn resolve_voice(source: &str, voice: usize) -> String {
        let mut validator = Validator::init().unwrap();
        let output = validator.analyze(source);

        assert!(!output.has_error(), "{:?}", output.diagnostics);

        let builder = LyricsBuilder::new(DummyMeasurer {});
        let builder_output = builder.build_map::<TextVisitor>(&output, 0);

        LyricsResolver::new(voice, builder_output.lyrics_map)
            .process::<TextVisitor>(&output)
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
