use crate::{RenderOptions, fonts::Fonts, model::System, renderer::geometry::NoteMetrics};

#[derive(Clone, Copy)]
pub struct LayoutContext<'a, 'b> {
    pub system: &'a System<'b>,
    pub fonts: &'a Fonts,
    pub note_metrics: NoteMetrics,
    pub options: &'a RenderOptions,
}
