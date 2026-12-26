use std::collections::BTreeMap;

use voxalfa_core::{
    ast::{
        directives::{BoxAssignment, VoiceLabelDisplay},
        symbols::VoiceId,
    },
    data_types::{Jump, Key, KeyAccidental},
    output::FinalOutput,
};

use crate::{fonts::Fonts, options::RenderOptions};

pub fn key_label(key: Key) -> String {
    let mut text = key.to_string();

    match key.accidental {
        KeyAccidental::Neutral => {}
        KeyAccidental::Flat => {
            text.pop();
            text.push('♭');
        }
        KeyAccidental::Sharp => {
            text.pop();
            text.push('♯');
        }
    }

    text
}

pub fn jump_label(jump: Jump, repeat: Option<usize>) -> String {
    let label = match jump {
        Jump::DS(0) => "D.S.".to_string(),
        Jump::DS(index) => format!("D.S. {index}"),
        Jump::DC => "D.C.".to_string(),
        Jump::DSC => "D.S. al Coda".to_string(),
        Jump::DSF => "D.S. al Fine".to_string(),
        Jump::DCC => "D.C. al Coda".to_string(),
        Jump::DCF => "D.C. al Fine".to_string(),
    };

    match repeat {
        Some(count) => format!("{label} x {count}"),
        None => label,
    }
}

pub fn build_voice_map(data: &FinalOutput) -> BTreeMap<VoiceId, String> {
    let mut labels = BTreeMap::new();
    let voice_directive = data.header.directives.voice.as_ref();

    if let Some(voices) = data.header.get_params(|p| &p.voices) {
        for (id, voice) in voices.iter().enumerate() {
            let mut name = voice.value.to_string();

            if let Some(directive) = voice_directive {
                if let Some(alias) = directive.names.get(id) {
                    name = alias.clone();
                }
            }

            labels.insert(id, name);
        }
    }

    labels
}

pub fn format_voice_names(labels: &BTreeMap<VoiceId, String>, voice_ids: &[VoiceId]) -> String {
    voice_ids
        .iter()
        .filter_map(|id| labels.get(id))
        .cloned()
        .collect::<Vec<_>>()
        .join(", ")
}

pub fn label_padding(data: &FinalOutput, fonts: &Fonts, options: &RenderOptions) -> f32 {
    if options.system_layout.voice_label == VoiceLabelDisplay::Never {
        return 0.0;
    }

    let mut max_width: f32 = 0.0;
    let labels = build_voice_map(data);
    let selection = data.header.voice_selection();

    let lines = data
        .body
        .sections
        .iter()
        .flat_map(|section| &section.items)
        .flat_map(|sub_section| &sub_section.solfa);

    for line in lines {
        let mut ids = Vec::new();

        for voice in &line.voices {
            if selection.includes(voice.voice_id) {
                ids.push(voice.voice_id);
            }
        }

        if ids.is_empty() {
            continue;
        }

        let text = format_voice_names(&labels, &ids);
        let width = fonts.label.voice.width(&text);

        max_width = max_width.max(width);
    }

    max_width + options.elements.voice_label.x_space()
}
