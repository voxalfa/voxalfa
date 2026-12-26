use crate::{
    model::{MarkerKind, VoiceInstance},
    renderer::context::LayoutContext,
};

use super::{
    constants::*,
    markers::MarkerLayout,
    systems::{SystemRow, SystemRowKind},
};

impl MarkerLayout {
    pub fn has_voice_dynamic(
        &self,
        voice: &VoiceInstance,
        global_voice: Option<usize>,
    ) -> bool {
        Some(voice.id) != global_voice
            && self.markers.iter().any(|marker| {
                marker.kind == MarkerKind::Dynamic
                    && marker.voice.as_ref().map(|item| item.id) == Some(voice.id)
            })
    }

    pub fn place_voice_dynamics(&mut self, ctx: &LayoutContext, rows: &[SystemRow]) {
        let global_voice = ctx.system.voices.first().map(|voice| voice.id);
        let offset = ctx.fonts.label.dynamic.size() * SPAN_VOICE_GAP;

        let dynamics_marker = self
            .markers
            .iter_mut()
            .filter(|marker| marker.kind == MarkerKind::Dynamic);

        for marker in dynamics_marker {
            let Some(voice) = marker.voice.as_ref() else {
                continue;
            };

            if global_voice == Some(voice.id) {
                continue;
            }

            let Some(row) = voice_row(rows, voice.id) else {
                continue;
            };

            marker.y = row.y - offset;
        }
    }
}

pub fn voice_row(rows: &[SystemRow], id: usize) -> Option<&SystemRow> {
    rows.iter()
        .find(|row| matches!(&row.kind, SystemRowKind::Voice(current) if current.id == id))
}
