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
    resolver::{label::key_label, pulse::PulseResolver, system::build_systems},
};

pub use crate::resolver::notes::NoteMetrics;

type PulseId = usize;

pub fn resolve<'a>(
    data: &'a FinalOutput,
    fonts: &Fonts,
    options: &RenderOptions,
    content_width: f32,
) -> Result<ResolvedScore<'a>> {
    let header = build_header(data, options);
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
    let min_pulse = note_metrics.resolve_pulse_width(&data.body.sections, fonts);
    let base_pulse_width = min_pulse + system.pulse_padding;

    println!("min_pulse_width: {min_pulse}");

    let lyrics = lyrics::build(&fonts.text.lyric, data, max_factor, base_pulse_width);
    let pulse_width = base_pulse_width.max(lyrics.pulse_width);

    let pulse_resolver = PulseResolver::new(data, &locale, lyrics, default_time);
    let pulse_output = pulse_resolver.resolve();
    let systems = build_systems(pulse_output, pulse_width, content_width);

    Ok(ResolvedScore {
        header,
        systems,
        note_metrics,
    })
}

fn build_header(data: &FinalOutput, options: &RenderOptions) -> HeaderView {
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
        .map(|meter| meter.to_string());

    let bpm = data.header.get_params(|p| &p.tempo).copied();

    let tempo = bpm
        .and_then(|b| options.tempo_aliases.iter().find(|t| t.value == b))
        .map(|t| t.display.clone())
        .or(bpm.map(|b| b.to_string()));

    HeaderView {
        title,
        authors,
        composers,
        arrangers,
        language,
        description,
        key,
        time,
        bpm,
        tempo,
        meter,
        rows: data.header.directives.rows.clone(),
    }
}
