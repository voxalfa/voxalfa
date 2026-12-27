use voxalfa_core::{ast::directives::Row, output::lyrics::ResolvedLyrics};

use crate::{
    fonts::Fonts,
    model::{HeaderView, ResolvedScore},
    options::RenderOptions,
    renderer::rows::{RowCollection, RowContext, RowLayout, layout_rows},
};

struct ExtraRowContext<'a, 'b> {
    score: &'a ResolvedScore<'b>,
}

impl RowContext for ExtraRowContext<'_, '_> {
    fn header(&self) -> &HeaderView {
        &self.score.header
    }

    fn lyrics(&self) -> Option<&ResolvedLyrics> {
        Some(&self.score.lyrics)
    }
}

pub fn layout_extra_row(
    row: &Row,
    score: &ResolvedScore,
    fonts: &Fonts,
    options: &RenderOptions,
) -> RowLayout {
    let context = ExtraRowContext { score };

    let collection = RowCollection {
        rows: std::slice::from_ref(row),
        context: &context,
        left: options.page_margin.left,
        right: options.page.width - options.page_margin.right,
    };

    layout_rows(collection, fonts, options)
}
