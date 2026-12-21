use voxalfa_core::ast::directives::{BoxAssignment, Row, Template, TemplateField, TemplatePart};

use crate::{
    fonts::Fonts,
    locale::Locale,
    model::HeaderView,
    options::RenderOptions,
    renderer::rows::{RowCollection, RowContext, RowLayout, cell_parts, field, layout_rows},
};

struct HeaderContext<'a> {
    header: &'a HeaderView,
}

impl RowContext for HeaderContext<'_> {
    fn header(&self) -> &HeaderView {
        self.header
    }
}

pub fn layout_header(header: &HeaderView, fonts: &Fonts, options: &RenderOptions) -> RowLayout {
    let rows = if header.rows.is_empty() {
        default_rows(header)
    } else {
        header.rows.clone()
    };

    let context = HeaderContext { header };
    let style = &options.header_layout;
    let left = options.page_margin.left + style.left();
    let right = options.page.width - options.page_margin.right - style.right();

    let row_collection = RowCollection {
        rows: &rows,
        context: &context,
        left,
        right,
    };

    layout_rows(row_collection, fonts, options)
}

fn default_rows(header: &HeaderView) -> Vec<Row> {
    let author_only = !header.authors.is_empty() && header.composers.is_empty();
    let key_template = resolve_key_template(header);

    let tempo_template = Template::new(vec![
        TemplatePart::Text("M. ".to_string()),
        TemplatePart::field(TemplateField::Tempo),
        TemplatePart::Text(".".to_string()),
    ]);

    vec![
        Row {
            center: Some(cell_parts(&[(field(TemplateField::Title), "title-text")])),
            style: Some("title-row".to_string()),
            ..Default::default()
        },
        Row {
            left: (!author_only)
                .then_some(cell_parts(&[(field(TemplateField::Author), "author-text")])),
            center: Some(cell_parts(&[(field(TemplateField::Meter), "meter-text")])),
            right: Some(cell_parts(&[(
                field(TemplateField::Composer),
                "composer-text",
            )])),
            style: Some("author-row".to_string()),
            ..Default::default()
        },
        Row {
            right: Some(cell_parts(&[(
                field(TemplateField::Arranger),
                "arranger-text",
            )])),
            style: Some("author-row".to_string()),
            ..Default::default()
        },
        Row {
            left: Some(cell_parts(&[
                (key_template, "key-text"),
                (field(TemplateField::Time), "time-text"),
                (tempo_template, "bpm-label"),
            ])),
            right: author_only
                .then_some(cell_parts(&[(field(TemplateField::Author), "author-text")])),
            ..Default::default()
        },
    ]
}

fn resolve_key_template(header: &HeaderView) -> Template {
    let locale = Locale::from_language(header.language.as_deref());
    let prefix = locale.key_prefix();

    Template::new(vec![
        TemplatePart::Text(format!("{prefix} ")),
        TemplatePart::field(TemplateField::Key),
    ])
}
