use voxalfa_core::ast::directives::{Row, Template, TemplateField, TemplatePart};

use crate::{
    fonts::Fonts,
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
        default_rows(header, options)
    } else {
        header.rows.clone()
    };

    let context = HeaderContext { header };

    let row_collection = RowCollection {
        rows: &rows,
        context: &context,
    };

    layout_rows(row_collection, fonts, options)
}

fn default_rows(header: &HeaderView, options: &RenderOptions) -> Vec<Row> {
    let (tempo_style, tempo_template) = resolve_tempo_template(header, options);

    vec![
        Row {
            center: Some(cell_parts(&[(field(TemplateField::Title), "title-text")])),
            style: Some("header-row".to_string()),
            ..Default::default()
        },
        Row {
            left: Some(cell_parts(&[(field(TemplateField::Author), "author-text")])),
            center: Some(cell_parts(&[(field(TemplateField::Meter), "meter-text")])),
            right: Some(cell_parts(&[(
                field(TemplateField::Composer),
                "composer-text",
            )])),
            style: Some("header-row".to_string()),
        },
        Row {
            right: Some(cell_parts(&[(
                field(TemplateField::Arranger),
                "arranger-text",
            )])),
            style: Some("header-row".to_string()),
            ..Default::default()
        },
        Row {
            left: Some(cell_parts(&[
                (field(TemplateField::Key), "key-text"),
                (field(TemplateField::Time), "time-text"),
                (tempo_template, &tempo_style),
            ])),
            ..Default::default()
        },
    ]
}

fn resolve_tempo_template(header: &HeaderView, options: &RenderOptions) -> (String, Template) {
    let tempo_alias = options
        .tempo_aliases
        .iter()
        .find(|t| header.bpm == Some(t.value));

    match tempo_alias {
        Some(alias) => (
            alias.style.clone().unwrap_or("tempo-label".to_string()),
            Template::new(vec![TemplatePart::Text(alias.display.clone())]),
        ),
        None => (
            "bpm-label".to_string(),
            Template::new(vec![
                TemplatePart::Text("M. ".to_string()),
                TemplatePart::Field(TemplateField::Bpm),
                TemplatePart::Text(".".to_string()),
            ]),
        ),
    }
}
