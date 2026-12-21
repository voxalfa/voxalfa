use voxalfa_core::ast::directives::{BoxAssignment, Row, TemplateField};

use crate::{
    fonts::Fonts,
    model::HeaderView,
    options::RenderOptions,
    renderer::rows::{RowCollection, RowContext, RowLayout, cell_parts, field, layout_rows},
};

struct FooterContext<'a> {
    header: &'a HeaderView,
    page: usize,
}

impl RowContext for FooterContext<'_> {
    fn header(&self) -> &HeaderView {
        self.header
    }

    fn page(&self) -> Option<usize> {
        Some(self.page)
    }
}

pub fn layout_footer(
    rows: &[Row],
    header: &HeaderView,
    page: usize,
    fonts: &Fonts,
    options: &RenderOptions,
) -> RowLayout {
    let rows = if rows.is_empty() {
        default_footer_rows()
    } else {
        rows.to_vec()
    };

    let context = FooterContext { header, page };
    let style = &options.footer_layout;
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

pub fn default_footer_rows() -> Vec<Row> {
    vec![Row {
        center: Some(cell_parts(&[(field(TemplateField::Page), "footer-text")])),
        ..Default::default()
    }]
}
