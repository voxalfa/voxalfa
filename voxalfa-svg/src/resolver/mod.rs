mod index;
mod label;
mod pulse;
mod system;

use voxalfa_core::{
    data_types::StaticTempo,
    output::{FinalOutput, lyrics::LyricsBuilder},
};

use crate::{
    error::{Error, Result},
    fonts::Fonts,
    locale::Locale,
    model::*,
    options::RenderOptions,
    resolver::{label::key_label, pulse::PulseResolver, system::build_systems},
    visitor::SvgVisitor,
};

type PulseId = usize;

pub fn resolve<'a>(
    data: &'a FinalOutput,
    fonts: &Fonts,
    options: &RenderOptions,
    content_width: f32,
) -> Result<ResolvedScore<'a>> {
    let header = build_header(data);

    let default_time = data
        .header
        .get_params(|p| &p.time)
        .copied()
        .ok_or(Error::MissingHeader("time"))?;

    let language = data.header.get_metadata(|m| &m.language);
    let locale = Locale::from_language(language.map(String::as_str));
    let max_factor = data.resolve_maximum_factor();

    let lyrics_builder = LyricsBuilder::new(&fonts.text.lyric);
    let (ref_col, lyrics_map) = lyrics_builder.build_map::<SvgVisitor>(data, max_factor);
    let lead_width = compute_lead_width(fonts);

    let pulse_resolver = PulseResolver::new(data, &locale, lyrics_map, default_time);
    let pulse_output = pulse_resolver.resolve();

    let max_columns = pulse_output
        .pulses
        .iter()
        .map(|pulse| pulse.max_column)
        .max()
        .unwrap_or(1) as f32;

    let lyrics_width = max_factor as f32 * ref_col.width
        + (max_columns) * (lead_width + options.elements.lyrics.x_space())
        - lead_width;

    let note_column = options.system_layout.min_col_width
        + options.system_layout.col_padding
        + lead_width
        + options.elements.note.x_space();

    let pulse_width = if ref_col.width > 0.0 {
        lyrics_width
    } else {
        max_columns * note_column
    };

    let systems = build_systems(pulse_output, pulse_width, content_width);

    Ok(ResolvedScore {
        header,
        systems,
        lead_width,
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

    let tempo_param = data.header.get_params(|p| &p.tempo);
    let is_bpm = tempo_param.is_some_and(|tempo| matches!(tempo, StaticTempo::Custom(_)));

    let tempo = tempo_param.map(|tempo| {
        if matches!(tempo, StaticTempo::Custom(_)) {
            format!("M. {tempo}.")
        } else {
            format!("{tempo}.")
        }
    });

    let meter = data
        .header
        .get_metadata(|m| &m.meter)
        .map(|meter| meter.to_string());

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
        is_bpm,
        meter,
        rows: data.header.directives.rows.clone(),
    }
}

fn compute_lead_width(fonts: &Fonts) -> f32 {
    fonts
        .text
        .note
        .width(".,")
        .max(fonts.text.note.width("!"))
        .max(fonts.text.note.width(":"))
        .max(4.0)
}
