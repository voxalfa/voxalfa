use voxalfa_core::ast::directives::{Row, TemplateField};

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
        default_rows(header.is_bpm)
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

fn default_rows(is_bpm: bool) -> Vec<Row> {
    let tempo = if is_bpm { "bpm-label" } else { "tempo-label" };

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
                (field(TemplateField::Tempo), tempo),
            ])),
            ..Default::default()
        },
    ]
}
