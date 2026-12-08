mod defs;
mod primitives;
mod rows;
mod systems;

use std::fmt::Write;

use voxalfa_core::{data_types::TimeSignature, output::FinalOutput};

use crate::{
    error::Result,
    fonts::{FontFaces, Fonts},
    model::System,
    options::RenderOptions,
    renderer::{
        constants::{BRACE_PADDING_LEFT, BRACE_PADDING_RIGHT},
        context::LayoutContext,
        footer::layout_footer,
        geometry::system_width,
        header::layout_header,
        systems::{SystemLayout, layout_system},
    },
    resolver::resolve,
};

use defs::emit_defs;
use rows::emit_rows;
use systems::{SystemPlacement, emit_system};

const INITIAL_SVG_CAPACITY: usize = 32 * 1024;

pub fn render_pages(
    data: &FinalOutput,
    options: &RenderOptions,
    faces: &FontFaces,
) -> Result<Vec<String>> {
    let mut options = options.clone();

    options.apply_directives(&data.header.directives);

    let options = &options;
    let fonts = Fonts::with_faces(options, faces)?;
    let brace_padding = brace_padding(&fonts);
    let content_width = options.printable_width() - brace_padding.0 - brace_padding.1;
    let score = resolve(data, &fonts, options, content_width)?;
    let header = layout_header(&score.header, &fonts, options);

    let system_layouts = score
        .systems
        .iter()
        .map(|system| {
            layout_system(&LayoutContext {
                system,
                fonts: &fonts,
                note_metrics: score.note_metrics,
                options,
            })
        })
        .collect::<Vec<_>>();

    let pages = paginate(&system_layouts, header.height, options);
    let page_count = pages.len();
    let max_pulses_per_line = max_pulses_per_line(&score.systems, content_width);

    let mut result = Vec::with_capacity(page_count);
    let mut current_offset = 0.0;
    let mut currente_time: Option<TimeSignature> = None;

    for (page_id, page) in pages.iter().enumerate() {
        let mut svg = String::with_capacity(INITIAL_SVG_CAPACITY);

        writeln!(
            svg,
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {:.2} {:.2}" width="{:.2}px" height="{:.2}px">"#,
            options.page.width, options.page.height, options.page.width, options.page.height,
        )?;

        emit_defs(&mut svg, &fonts, options)?;

        writeln!(
            svg,
            r##"<rect x="0" y="0" width="{:.2}" height="{:.2}" fill="#ffffff"/>"##,
            options.page.width, options.page.height,
        )?;

        if page_id == 0 {
            let header_offset = options.page_margin.top
                + options.header_layout.margin.top
                + options.header_layout.padding.top;

            emit_rows(&mut svg, &header, header_offset)?;
        }

        for placed in &page.systems {
            let system = &score.systems[placed.index];
            let measure_pulses = system.time.top as usize;

            if currente_time != Some(system.time) {
                let overflow = system.pulses.len() + measure_pulses > max_pulses_per_line;

                if overflow {
                    let width = system_width(system);
                    current_offset = (content_width - width) / 2.0;
                }

                currente_time = Some(system.time);
            }

            let system = &score.systems[placed.index];

            let placement = SystemPlacement {
                system,
                layout: &system_layouts[placed.index],
                y: placed.y,
                body_offset: current_offset,
                brace_padding_left: brace_padding.0,
                is_last_system: placed.index + 1 == score.systems.len(),
            };

            emit_system(&mut svg, &fonts, &score, placement, options)?;
        }

        let footer_rows = &data.header.directives.footer_rows;

        if !footer_rows.is_empty() || page_count > 1 {
            let footer = layout_footer(footer_rows, &score.header, page_id + 1, &fonts, options);
            let config = &options.footer_layout;
            let footer_height = config.padding.top + footer.height + config.padding.bottom;
            let available = options.page_margin.bottom - footer_height;
            let center = config.center.unwrap_or(true);
            let offset = if center { available / 2.0 } else { 0.0 };
            let band_top = options.page.height - options.page_margin.bottom;
            let footer_top = band_top + config.padding.top + offset;

            emit_rows(&mut svg, &footer, footer_top)?;
        }

        writeln!(svg, "</svg>")?;

        result.push(svg);
    }

    Ok(result)
}

fn brace_padding(fonts: &Fonts) -> (f32, f32) {
    let size = fonts.text.note.size();
    (size * BRACE_PADDING_LEFT, size * BRACE_PADDING_RIGHT)
}

fn max_pulses_per_line(systems: &[System<'_>], printable_width: f32) -> usize {
    let pulse_width = systems
        .first()
        .and_then(|system| system.pulses.first())
        .map(|pulse| pulse.pulse_width)
        .unwrap_or(0.0);

    if pulse_width <= 0.0 {
        0
    } else {
        (printable_width / pulse_width).floor() as usize
    }
}

fn paginate(layouts: &[SystemLayout], header_height: f32, options: &RenderOptions) -> Vec<Page> {
    let footer = &options.footer_layout;
    let bottom = (options.page.height - options.page_margin.bottom - footer.margin.top).max(0.0);
    let header = &options.header_layout;
    let system = &options.system_layout.block;

    let mut pages = vec![Page::default()];
    let mut y = options.page_margin.top;

    if header_height > 0.0 {
        y += header.margin.top + header.padding.top + header_height + header.padding.bottom;
        y += header.margin.bottom;
    }

    for (index, layout) in layouts.iter().enumerate() {
        let mut top = y + system.margin.top;
        let required = top + layout.height + system.margin.bottom;

        if required > bottom && !pages.last().unwrap().systems.is_empty() {
            pages.push(Page::default());
            y = options.page_margin.top;
            top = y + system.margin.top;
        }

        pages
            .last_mut()
            .unwrap()
            .systems
            .push(PlacedSystem { index, y: top });

        y = top + layout.height + system.margin.bottom;
    }

    pages
}

#[derive(Debug, Default)]
struct Page {
    systems: Vec<PlacedSystem>,
}

#[derive(Debug)]
struct PlacedSystem {
    index: usize,
    y: f32,
}
