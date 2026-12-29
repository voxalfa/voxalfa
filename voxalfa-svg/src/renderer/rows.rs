use voxalfa_core::{
    ast::directives::{
        BoxAssignment, ElementStyle, Row, RowCell, Template, TemplateField, TemplatePart, TextAlign,
    },
    output::lyrics::ResolvedLyrics,
};

use crate::{
    fonts::{FontMetrics, Fonts},
    model::{HeaderView, TextAnchor, TextUnderline},
    options::RenderOptions,
    renderer::{border::BorderBox, collision::Rect},
};

fn render_list(values: &[String], index: Option<usize>) -> String {
    match index {
        Some(index) => index
            .checked_sub(1)
            .and_then(|index| values.get(index))
            .cloned()
            .unwrap_or_default(),
        None => values.join("\n"),
    }
}

pub trait RowContext {
    fn header(&self) -> &HeaderView;

    fn page(&self) -> Option<usize> {
        None
    }

    fn lyrics(&self) -> Option<&ResolvedLyrics> {
        None
    }

    fn value(&self, field: TemplateField, index: Option<usize>) -> String {
        let header = self.header();

        match field {
            TemplateField::Title => header.title.clone().unwrap_or_default(),
            TemplateField::Author => render_list(&header.authors, index),
            TemplateField::Composer => render_list(&header.composers, index),
            TemplateField::Arranger => render_list(&header.arrangers, index),
            TemplateField::Key => header.key.clone().unwrap_or_default(),
            TemplateField::Time => header.time.clone().unwrap_or_default(),
            TemplateField::Tempo => header.tempo.clone().unwrap_or_default(),
            TemplateField::Meter => header.meter.clone().unwrap_or_default(),
            TemplateField::Language => header.language.clone().unwrap_or_default(),
            TemplateField::Description => header.description.clone().unwrap_or_default(),
            TemplateField::Page => self.page().map(|page| page.to_string()).unwrap_or_default(),
            TemplateField::Verse => match self.lyrics() {
                Some(lyrics) => render_list(&lyrics.verses, index),
                None => String::new(),
            },
            TemplateField::Refrain => match self.lyrics() {
                Some(lyrics) => render_list(&lyrics.refrains, index),
                None => String::new(),
            },
        }
    }
}

pub struct RowCollection<'a> {
    pub rows: &'a [Row],
    pub context: &'a dyn RowContext,
    pub left: f32,
    pub right: f32,
}

pub fn layout_rows(
    collection: RowCollection<'_>,
    fonts: &Fonts,
    options: &RenderOptions,
) -> RowLayout {
    let mut rows = RowLayoutBuilder::new(collection, fonts, options);

    rows.push_rows();
    rows.into_layout()
}

#[derive(Clone)]
struct RowTextStyle<'a> {
    class: String,
    font: &'a FontMetrics,
    element: &'a ElementStyle,
}

struct RowTextStyles<'a> {
    fonts: &'a Fonts,
    options: &'a RenderOptions,
}

macro_rules! impl_header_styles {
    ($($name:literal => ($group:ident . $metric:ident, $style:ident)),* $(,)?) => {
        impl<'a> RowTextStyles<'a> {
            fn get(&self, name: &str) -> Option<RowTextStyle<'a>> {
                match name {
                    $(
                        $name => Some(RowTextStyle {
                            class: $name.to_string(),
                            font: &self.fonts.$group.$metric,
                            element: &self.options.elements.$style,
                        }),
                    )*
                    _ => self.custom(name),
                }
            }
        }
    };
}

impl_header_styles! {
    "title-text" => (text.title, title),
    "author-text" => (text.author, author),
    "arranger-text" => (text.arranger, author),
    "composer-text" => (text.composer, composer),
    "header-text" => (text.header, header),
    "title-row" => (text.title, title_row),
    "author-row" => (text.author, author_row),
    "key-text" => (text.key, key),
    "time-text" => (text.time, time),
    "meter-text" => (text.meter, meter),
    "note-text" => (text.note, note),
    "octave-text" => (text.octave, octave),
    "superscript-text" => (label.script, script),
    "bridge-text" => (text.note2, note2),
    "bridge-octave-text" => (text.octave2, octave2),
    "lyrics-text" => (text.lyric, lyrics),
    "divider-text" => (text.divider, divider),
    "footer-text" => (text.footer, footer),
    "key-label" => (label.key, key_label),
    "time-label" => (label.time, time_label),
    "tempo-label" => (label.tempo, tempo),
    "bpm-label" => (label.bpm, bpm),
    "jump-label" => (label.jump, jump),
    "mark-label" => (label.mark, mark),
    "dynamic-label" => (label.dynamic, dynamic),
    "volta-label" => (label.volta, volta),
}

impl<'a> RowTextStyles<'a> {
    fn new(fonts: &'a Fonts, options: &'a RenderOptions) -> Self {
        Self { fonts, options }
    }

    fn text(&self) -> RowTextStyle<'a> {
        self.get("header-text")
            .expect("header-text style is predefined")
    }

    fn custom(&self, name: &str) -> Option<RowTextStyle<'a>> {
        Some(RowTextStyle {
            class: name.to_string(),
            font: self.fonts.custom.get(name)?,
            element: self.options.elements.custom.get(name)?,
        })
    }
}

struct TextSegment<'a> {
    text: String,
    style: RowTextStyle<'a>,
    id: usize,
}

struct Cell<'a> {
    segments: Vec<TextSegment<'a>>,
    style: RowTextStyle<'a>,
    x: f32,
    anchor: TextAnchor,
}

struct RowLayoutBuilder<'a> {
    source: &'a [Row],
    context: &'a dyn RowContext,
    fonts: &'a Fonts,
    options: &'a RenderOptions,
    rows: Vec<LayoutRow>,
    left: f32,
    right: f32,
}

impl<'a> RowLayoutBuilder<'a> {
    fn new(collection: RowCollection<'a>, fonts: &'a Fonts, options: &'a RenderOptions) -> Self {
        Self {
            source: collection.rows,
            context: collection.context,
            fonts,
            options,
            rows: Vec::new(),
            left: collection.left,
            right: collection.right,
        }
    }

    fn style(&self, name: &str) -> RowTextStyle<'a> {
        let styles = RowTextStyles::new(self.fonts, self.options);

        styles.get(name).unwrap_or_else(|| styles.text())
    }

    fn push_rows(&mut self) {
        for row in self.source {
            let style = self.row_style(row);
            let texts = self.row_texts(row, style);

            if !texts.is_empty() {
                self.push_row(texts, style);
            }
        }
    }

    fn row_style(&self, row: &Row) -> Option<&'a ElementStyle> {
        let name = row.style.as_deref()?;
        RowTextStyles::new(self.fonts, self.options)
            .get(name)
            .map(|style| style.element)
    }

    fn row_texts(&self, row: &Row, style: Option<&ElementStyle>) -> Vec<RowText> {
        let inset_left = style.map_or(0.0, ElementStyle::left);
        let inset_right = style.map_or(0.0, ElementStyle::right);
        let left = self.left + inset_left;
        let right = self.right - inset_right;
        let center = (left + right) / 2.0;

        let cells = [
            self.cell(row.left.as_ref(), left, TextAnchor::Start),
            self.cell(row.center.as_ref(), center, TextAnchor::Middle),
            self.cell(row.right.as_ref(), right, TextAnchor::End),
        ];

        let widths = self.cell_widths(&cells, (right - left).max(0.0));
        let mut texts = Vec::new();

        for (cell, width) in cells.into_iter().zip(widths) {
            if let Some(cell) = cell {
                texts.extend(self.wrap_cell(cell, width));
            }
        }

        texts
    }

    fn cell(&self, cell: Option<&RowCell>, x: f32, anchor: TextAnchor) -> Option<Cell<'a>> {
        let cell = cell?;
        let mut segments = Vec::new();

        for (index, template) in cell.templates.iter().enumerate() {
            let style = cell
                .styles
                .get(index)
                .and_then(|name| RowTextStyles::new(self.fonts, self.options).get(name))
                .unwrap_or_else(|| self.style("header-text"));

            for part in &template.parts {
                match part {
                    TemplatePart::Text(text) => {
                        if !text.is_empty() {
                            segments.push(TextSegment {
                                text: text.clone(),
                                style: style.clone(),
                                id: index,
                            });
                        }
                    }
                    TemplatePart::Field {
                        field,
                        index: field_index,
                    } => segments.push(TextSegment {
                        text: self.field_value(*field, *field_index),
                        style: style.clone(),
                        id: index,
                    }),
                }
            }
        }

        if segments
            .iter()
            .all(|segment| segment.text.trim().is_empty())
        {
            return None;
        }

        let style = segments
            .first()
            .map(|segment| segment.style.clone())
            .unwrap_or_else(|| self.style("header-text"));

        Some(Cell {
            segments,
            style,
            x,
            anchor,
        })
    }

    fn cell_widths(&self, cells: &[Option<Cell<'a>>; 3], available: f32) -> [f32; 3] {
        let count = cells.iter().flatten().count();

        if count == 0 {
            return [0.0; 3];
        }

        let width = available / count as f32;

        cells
            .each_ref()
            .map(|cell| if cell.is_some() { width } else { 0.0 })
    }

    fn wrap_cell(&self, cell: Cell<'a>, width: f32) -> Vec<RowText> {
        let element = &cell.style.element;
        let available = (width - element.x_space()).max(1.0);
        let lines = self.wrap_segments(&cell.segments, available);
        let mut texts = Vec::new();

        if let Some(align) = element.text_align {
            let widths = lines
                .iter()
                .map(|segments| self.line_width(segments))
                .collect::<Vec<_>>();

            let block = widths.iter().copied().fold(0.0, f32::max);
            let start = self.line_start(&cell, block);

            for (line, segments) in lines.into_iter().enumerate() {
                let offset = match align {
                    TextAlign::Left => 0.0,
                    TextAlign::Center => (block - widths[line]) / 2.0,
                    TextAlign::Right => block - widths[line],
                };

                self.push_line(&mut texts, segments, start + offset, line);
            }

            return texts;
        }

        for (line, segments) in lines.into_iter().enumerate() {
            if let [segment] = segments.as_slice() {
                texts.push(
                    RowText::new(
                        segment.text.clone(),
                        cell.x,
                        cell.anchor,
                        segment.style.clone(),
                    )
                    .at_line(line),
                );

                continue;
            }

            let width = self.line_width(&segments);
            let start = self.line_start(&cell, width);

            self.push_line(&mut texts, segments, start, line);
        }

        texts
    }

    fn line_start(&self, cell: &Cell<'a>, width: f32) -> f32 {
        let element = &cell.style.element;

        match cell.anchor {
            TextAnchor::Start => cell.x + element.left(),
            TextAnchor::Middle => cell.x + (element.left() - element.right() - width) / 2.0,
            TextAnchor::End => cell.x - element.right() - width,
        }
    }

    fn push_line(
        &self,
        texts: &mut Vec<RowText>,
        segments: Vec<TextSegment<'a>>,
        mut x: f32,
        line: usize,
    ) {
        let mut previous: Option<(usize, RowTextStyle<'a>)> = None;

        for segment in segments {
            if let Some((index, style)) = &previous
                && *index != segment.id
            {
                x += style.element.gap_to(segment.style.element);
            }

            let segment_width = segment.style.font.width(&segment.text);
            let index = segment.id;
            let style = segment.style.clone();

            texts.push(RowText::start(segment.text, x, segment.style, line));
            x += segment_width;
            previous = Some((index, style));
        }
    }

    fn line_width(&self, segments: &[TextSegment<'a>]) -> f32 {
        let mut width = 0.0;
        let mut previous: Option<&TextSegment<'a>> = None;

        for segment in segments {
            if let Some(previous) = previous {
                width += self.segment_gap(previous, segment);
            }

            width += segment.style.font.width(&segment.text);
            previous = Some(segment);
        }

        width
    }

    fn segment_gap(&self, previous: &TextSegment<'a>, current: &TextSegment<'a>) -> f32 {
        if previous.id == current.id {
            0.0
        } else {
            previous.style.element.gap_to(current.style.element)
        }
    }

    fn wrap_segments(&self, segments: &[TextSegment<'a>], width: f32) -> Vec<Vec<TextSegment<'a>>> {
        let mut lines = Vec::new();
        let mut line = Vec::new();
        let mut line_width = 0.0;

        for token in self.tokens(segments) {
            if token.text == "\n" {
                lines.push(self.merge(std::mem::take(&mut line)));
                line_width = 0.0;
                continue;
            }

            let token_width = token.style.font.width(&token.text);

            let gap = match line.last() {
                Some(previous) => self.segment_gap(previous, &token),
                None => 0.0,
            };

            if !line.is_empty() && line_width + gap + token_width > width {
                lines.push(self.merge(std::mem::take(&mut line)));
                line_width = token_width;
                line.push(token);
                continue;
            }

            line_width += gap + token_width;
            line.push(token);
        }

        if !line.is_empty() {
            lines.push(self.merge(line));
        }

        if lines.is_empty() {
            lines.push(Vec::new());
        }

        lines
    }

    fn merge(&self, segments: Vec<TextSegment<'a>>) -> Vec<TextSegment<'a>> {
        let mut merged: Vec<TextSegment<'a>> = Vec::new();

        for segment in segments {
            if let Some(last) = merged.last_mut()
                && last.id == segment.id
                && last.style.class == segment.style.class
            {
                last.text.push_str(&segment.text);
            } else {
                merged.push(segment);
            }
        }

        merged
    }

    fn tokens(&self, segments: &[TextSegment<'a>]) -> Vec<TextSegment<'a>> {
        let mut tokens = Vec::new();

        for segment in segments {
            let mut push = |text: String| {
                if !text.is_empty() {
                    tokens.push(TextSegment {
                        text,
                        style: segment.style.clone(),
                        id: segment.id,
                    });
                }
            };

            for (index, line) in segment.text.split('\n').enumerate() {
                if index > 0 {
                    push("\n".to_string());
                }

                let mut token = String::new();
                let mut space = None;

                for ch in line.chars() {
                    let is_space = ch.is_whitespace();

                    if space.is_some_and(|space| space != is_space) {
                        push(std::mem::take(&mut token));
                    }

                    space = Some(is_space);
                    token.push(ch);
                }

                push(token);
            }
        }

        tokens
    }

    fn field_value(&self, field: TemplateField, index: Option<usize>) -> String {
        self.context.value(field, index)
    }

    fn push_row(&mut self, mut texts: Vec<RowText>, style: Option<&ElementStyle>) {
        let first_line = texts.iter().map(|text| text.line).min().unwrap_or(0);
        let baseline = texts
            .iter()
            .filter(|text| text.line == first_line)
            .map(|text| text.baseline)
            .fold(0.0, f32::max);

        for text in texts.iter_mut() {
            text.baseline = baseline + text.line as f32 * text.line_height;
        }

        let height = texts
            .iter()
            .map(|text| text.baseline + text.bottom)
            .fold(0.0, f32::max);

        let border = style.map(|style| {
            let frame = &style.box_style;

            let rect = Rect {
                left: self.left + frame.margin.left,
                right: self.right - frame.margin.right,
                top: frame.margin.top,
                bottom: frame.margin.top + frame.box_height(height),
            };

            BorderBox::new(rect, frame)
        });

        self.rows.push(LayoutRow {
            texts,
            height,
            top: style.map_or(0.0, ElementStyle::top),
            bottom: style.map_or(0.0, ElementStyle::bottom),
            border,
        });
    }

    fn into_layout(self) -> RowLayout {
        if self.rows.is_empty() {
            return RowLayout {
                lines: Vec::new(),
                borders: Vec::new(),
                height: 0.0,
            };
        }

        let mut lines = Vec::new();
        let mut borders = Vec::new();
        let mut y = 0.0;

        for row in self.rows {
            if let Some(mut border) = row.border {
                border.translate_y(y);
                borders.push(border);
            }

            y += row.top;

            for text in row.texts {
                lines.push(RowLine {
                    text: text.text,
                    class: text.class,
                    x: text.x,
                    y: y + text.baseline,
                    anchor: text.anchor,
                    underline: text.underline,
                });
            }

            y += row.height;
            y += row.bottom;
        }

        RowLayout {
            lines,
            borders,
            height: y,
        }
    }
}

#[derive(Debug)]
pub struct RowLine {
    pub text: String,
    pub class: String,
    pub x: f32,
    pub y: f32,
    pub anchor: TextAnchor,
    pub underline: Option<TextUnderline>,
}

#[derive(Debug)]
struct RowText {
    text: String,
    class: String,
    x: f32,
    baseline: f32,
    bottom: f32,
    line: usize,
    line_height: f32,
    anchor: TextAnchor,
    underline: Option<TextUnderline>,
}

impl RowText {
    fn new(text: impl Into<String>, x: f32, anchor: TextAnchor, style: RowTextStyle<'_>) -> Self {
        let text = text.into();
        let line_height = style.font.line_gap(style.element);
        let baseline = style.element.top() + style.font.ascent();

        Self {
            underline: style.font.underline(style.element, &text),
            text,
            class: style.class.clone(),
            x: anchor.align_x(x, style.element),
            baseline,
            bottom: style.font.descent() + style.element.bottom(),
            line: 0,
            line_height,
            anchor,
        }
    }

    fn start(text: impl Into<String>, x: f32, style: RowTextStyle<'_>, line: usize) -> Self {
        let text = text.into();
        let line_height = style.font.line_gap(style.element);
        let baseline = style.element.top() + style.font.ascent();

        Self {
            underline: style.font.underline(style.element, &text),
            text,
            class: style.class.clone(),
            x,
            baseline,
            bottom: style.font.descent() + style.element.bottom(),
            line,
            line_height,
            anchor: TextAnchor::Start,
        }
    }

    fn at_line(mut self, line: usize) -> Self {
        self.line = line;
        self
    }
}

#[derive(Debug)]
struct LayoutRow {
    texts: Vec<RowText>,
    height: f32,
    top: f32,
    bottom: f32,
    border: Option<BorderBox>,
}

#[derive(Debug)]
pub struct RowLayout {
    pub lines: Vec<RowLine>,
    pub borders: Vec<BorderBox>,
    pub height: f32,
}

pub fn field(field: TemplateField) -> Template {
    Template::new(vec![TemplatePart::field(field)])
}

pub fn cell_parts(parts: &[(Template, &str)]) -> RowCell {
    RowCell {
        templates: parts.iter().map(|(template, _)| template.clone()).collect(),
        styles: parts.iter().map(|(_, style)| style.to_string()).collect(),
    }
}
