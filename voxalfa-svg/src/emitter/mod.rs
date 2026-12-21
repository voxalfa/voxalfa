mod defs;
mod primitives;
mod rows;
mod systems;

use std::fmt::Write;

use voxalfa_core::{
    ast::directives::{BoxAssignment, Row},
    data_types::TimeSignature,
    output::FinalOutput,
};

use crate::{
    error::Result,
    fonts::{FontFaces, Fonts},
    model::{HeaderView, System},
    options::RenderOptions,
    renderer::{
        border::BorderBox,
        constants::{BRACE_PADDING_LEFT, BRACE_PADDING_RIGHT},
        context::LayoutContext,
        extra::layout_extra_row,
        footer::layout_footer,
        geometry::system_width,
        header::layout_header,
        rows::RowLayout,
        systems::{SystemLayout, layout_system},
    },
    resolver::resolve,
};

use defs::emit_defs;
use primitives::emit_border;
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
    let system_style = &options.system_layout.block;
    let content_width = options.printable_width()
        - system_style.left()
        - system_style.right()
        - brace_padding.0
        - brace_padding.1;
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

    let mut pagination = paginate(&system_layouts, header.height, options);
    let extra_rows = &data.header.directives.extra_rows;

    if !extra_rows.is_empty() {
        pagination.place_extra_rows(extra_rows, &score.header, &fonts, options);
    }

    let page_count = pagination.pages.len();
    let max_pulses_per_line = max_pulses_per_line(&score.systems, content_width);

    let mut result = Vec::with_capacity(page_count);
    let mut current_offset = 0.0;
    let mut currente_time: Option<TimeSignature> = None;

    for (page_id, page) in pagination.pages.iter().enumerate() {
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
            let style = &options.header_layout;
            let box_top = options.page_margin.top + style.box_style.margin.top;
            let border = BorderBox::from_block(options, style, box_top, header.height);

            emit_border(&mut svg, &border, 0.0)?;
            emit_rows(&mut svg, &header, options.page_margin.top + style.top())?;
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
            let style = &options.system_layout.block;
            let box_top = placed.y - style.box_style.border.top - style.box_style.padding.top;
            let border = BorderBox::from_block(
                options,
                style,
                box_top,
                system_layouts[placed.index].height,
            );

            emit_border(&mut svg, &border, 0.0)?;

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

        for placed in &page.extra_rows {
            emit_rows(&mut svg, &placed.layout, placed.y)?;
        }

        let footer_rows = &data.header.directives.footer_rows;

        if !footer_rows.is_empty() || page_count > 1 {
            let footer = layout_footer(footer_rows, &score.header, page_id + 1, &fonts, options);
            let style = &options.footer_layout;
            let footer_height = style.box_style.box_height(footer.height);
            let available = options.page_margin.bottom - footer_height;
            let center = style.center.unwrap_or(true);
            let offset = if center { available / 2.0 } else { 0.0 };
            let band_top = options.page.height - options.page_margin.bottom;
            let box_top = band_top + offset;
            let border = BorderBox::from_block(options, style, box_top, footer.height);

            emit_border(&mut svg, &border, 0.0)?;
            emit_rows(
                &mut svg,
                &footer,
                box_top + style.box_style.border.top + style.box_style.padding.top,
            )?;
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

fn paginate(layouts: &[SystemLayout], header_height: f32, options: &RenderOptions) -> Pagination {
    let page_bottom = options.page.height - options.page_margin.bottom;
    let bottom = (page_bottom - options.footer_layout.box_style.margin.top).max(0.0);

    let header = &options.header_layout;
    let system = &options.system_layout.block;

    let mut pages = vec![Page::default()];
    let mut y = options.page_margin.top;

    if header_height > 0.0 {
        y += header_height + header.y_space();
    }

    for (index, layout) in layouts.iter().enumerate() {
        let required = y + layout.height + system.y_space();

        if required > bottom && pages.last().is_some_and(|page| !page.is_empty()) {
            pages.push(Page::default());
            y = options.page_margin.top;
        }

        if let Some(page) = pages.last_mut() {
            page.systems.push(PlacedSystem {
                index,
                y: y + system.top(),
            });
        }

        y += layout.height + system.y_space();
    }

    Pagination { pages, y, bottom }
}

#[derive(Debug)]
struct Pagination {
    pages: Vec<Page>,
    y: f32,
    bottom: f32,
}

impl Pagination {
    fn place_extra_rows(
        &mut self,
        rows: &[Row],
        header: &HeaderView,
        fonts: &Fonts,
        options: &RenderOptions,
    ) {
        for row in rows {
            let layout = layout_extra_row(row, header, fonts, options);

            if layout.lines.is_empty() {
                continue;
            }

            let mut top = self.y;

            if top + layout.height > self.bottom
                && self.pages.last().is_some_and(|page| !page.is_empty())
            {
                self.pages.push(Page::default());
                top = options.page_margin.top;
            }

            let next_y = top + layout.height;

            if let Some(page) = self.pages.last_mut() {
                page.extra_rows.push(PlacedExtraRow { layout, y: top });
                self.y = next_y;
            }
        }
    }
}

#[derive(Debug, Default)]
struct Page {
    systems: Vec<PlacedSystem>,
    extra_rows: Vec<PlacedExtraRow>,
}

impl Page {
    fn is_empty(&self) -> bool {
        self.systems.is_empty() && self.extra_rows.is_empty()
    }
}

#[derive(Debug)]
struct PlacedSystem {
    index: usize,
    y: f32,
}

#[derive(Debug)]
struct PlacedExtraRow {
    layout: RowLayout,
    y: f32,
}
