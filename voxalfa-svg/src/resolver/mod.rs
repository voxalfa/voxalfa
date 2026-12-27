mod index;
mod label;
mod lyrics;
mod notes;
mod pulse;
mod system;

use voxalfa_core::output::FinalOutput;

use crate::{
    error::{Error, Result},
    fonts::Fonts,
    locale::Locale,
    model::*,
    options::RenderOptions,
    resolver::{
        label::{build_voice_map, key_label},
        pulse::PulseResolver,
        system::{SystemInput, build_systems},
    },
};

pub use crate::resolver::{label::label_padding, notes::NoteMetrics};

type PulseId = usize;

pub fn resolve<'a>(
    data: &'a FinalOutput,
    fonts: &Fonts,
    options: &RenderOptions,
    content_width: f32,
) -> Result<ResolvedScore<'a>> {
    let header = build_header(data);
    let system = &options.system_layout;

    let default_time = data
        .header
        .get_params(|p| &p.time)
        .copied()
        .ok_or(Error::MissingHeader("time"))?;

    let language = data.header.get_metadata(|m| &m.language);
    let locale = Locale::from_language(language.map(String::as_str));
    let metrics = data.resolve_pulse_metrics();
    let max_factor = metrics.max_factor;

    let note_metrics = NoteMetrics::new(fonts);
    let lyrics = lyrics::build(&fonts.text.lyric, data, max_factor);
    let extra_lyrics = lyrics::build_extra_lyrics(data);

    let pulse_resolver = PulseResolver::new(data, &locale, lyrics, default_time);
    let pulse_output = pulse_resolver.resolve();
    let pulse_padding = system.pulse_padding;

    let mut width_map = note_metrics.build_pulse_map(&pulse_output.pulses, fonts, pulse_padding);
    lyrics::fit_pulse_widths(&mut width_map, &pulse_output, pulse_padding);

    let input = SystemInput {
        pulse_output,
        width_map,
        voice_labels: &header.voice_labels,
        label_display: system.voice_label,
    };

    let systems = build_systems(input, content_width, system.pickup);

    Ok(ResolvedScore {
        header,
        systems,
        note_metrics,
        lyrics: extra_lyrics,
    })
}

fn build_header(data: &FinalOutput) -> HeaderView {
    let title = data.header.get_metadata(|m| &m.title).cloned();
    let description = data.header.get_metadata(|m| &m.description).cloned();
    let language = data.header.get_metadata(|m| &m.language).cloned();

    let authors = data.header.collect_meta_list(|m| &m.author);
    let composers = data.header.collect_meta_list(|m| &m.composer);
    let arrangers = data.header.collect_meta_list(|m| &m.arranger);

    let key = data
        .header
        .get_params(|p| &p.key)
        .map(|key| key_label(*key));

    let time = data
        .header
        .get_params(|p| &p.time)
        .map(|time| format!("{}/{}", time.top, time.bottom));

    let meter = data
        .header
        .get_metadata(|m| &m.meter)
        .map(|meter| format!("{meter}{}", if meter.ends_with('.') { "" } else { "." }));

    let tempo = data
        .header
        .get_params(|p| &p.tempo)
        .map(|bpm| bpm.to_string());

    let voice_labels = build_voice_map(data);

    HeaderView {
        title,
        authors,
        composers,
        arrangers,
        language,
        description,
        key,
        time,
        tempo,
        meter,
        voice_labels,
        rows: data.header.directives.rows.clone(),
    }
}
