mod index;
mod label;
mod pulse;
mod system;

use voxalfa_core::output::{FinalOutput, lyrics::LyricsBuilder};

use crate::{
    error::{Error, Result},
    fonts::Fonts,
    locale::Locale,
    model::*,
    options::RenderOptions,
    renderer::geometry::{NoteMetrics, note_width},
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
    let header = build_header(data, options);

    let default_time = data
        .header
        .get_params(|p| &p.time)
        .copied()
        .ok_or(Error::MissingHeader("time"))?;

    let language = data.header.get_metadata(|m| &m.language);
    let locale = Locale::from_language(language.map(String::as_str));
    let metrics = data.resolve_pulse_metrics();
    let max_factor = metrics.max_factor;
    let max_columns = metrics.max_columns as f32;

    let lyrics_builder = LyricsBuilder::new(&fonts.text.lyric);
    let builder_output = lyrics_builder.build_map::<SvgVisitor>(data, max_factor);
    let ref_col_width = builder_output.ref_col.width;
    let note_metrics = NoteMetrics::new(fonts);

    let pulse_resolver = PulseResolver::new(data, &locale, builder_output, default_time);
    let pulse_output = pulse_resolver.resolve();

    let system = &options.system_layout;
    let lyric_space = options.elements.lyrics.x_space();
    let lyrics_width = max_factor as f32 * ref_col_width + note_metrics.lead + lyric_space;
    let note_space = options.elements.note.x_space();
    let padding = system.pulse_padding;
    let note_column = note_metrics.lead + note_width(fonts) + note_space;

    let pulse_content = if ref_col_width > 0.0 {
        lyrics_width
    } else {
        max_columns * note_column
    };

    let pulse_width = pulse_content + padding;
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
