use voxalfa_core::ast::directives::Row;

use crate::{
    fonts::Fonts,
    model::HeaderView,
    options::RenderOptions,
    renderer::rows::{RowCollection, RowContext, RowLayout, layout_rows},
};

struct ExtraRowContext<'a> {
    header: &'a HeaderView,
}

impl RowContext for ExtraRowContext<'_> {
    fn header(&self) -> &HeaderView {
        self.header
    }
}

pub fn layout_extra_row(
    row: &Row,
    header: &HeaderView,
    fonts: &Fonts,
    options: &RenderOptions,
) -> RowLayout {
    let context = ExtraRowContext { header };

    let collection = RowCollection {
        rows: std::slice::from_ref(row),
        context: &context,
        left: options.page_margin.left,
        right: options.page.width - options.page_margin.right,
    };

    layout_rows(collection, fonts, options)
}
