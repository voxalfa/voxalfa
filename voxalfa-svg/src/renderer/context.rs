use voxalfa_core::ast::directives::SystemLayoutStyle;

use crate::{RenderOptions, fonts::Fonts, model::System, resolver::NoteMetrics};

use super::constants::{DYNAMIC_HAIRPIN_HEIGHT, SPAN_VOICE_GAP};

#[derive(Clone, Copy)]
pub struct LayoutContext<'a, 'b> {
    pub system: &'a System<'b>,
    pub fonts: &'a Fonts,
    pub note_metrics: NoteMetrics,
    pub options: &'a RenderOptions,
}

impl LayoutContext<'_, '_> {
    pub fn span_row_height(&self) -> f32 {
        let dynamic = &self.fonts.label.dynamic;
        let tempo = &self.fonts.label.tempo;
        let label_height = tempo.line_height().max(dynamic.line_height());
        let hairpin_height = dynamic.size() * DYNAMIC_HAIRPIN_HEIGHT;

        label_height.max(hairpin_height) + dynamic.size() * SPAN_VOICE_GAP
    }

    pub fn is_classic(&self) -> bool {
        self.options.system_layout.layout == SystemLayoutStyle::Classic
    }
}
