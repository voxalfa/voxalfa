use std::collections::BTreeMap;

use voxalfa_core::ast::directives::{
    BlockStyle, BoxStyle, EdgeValues, ElementStyle, HeaderDirective, Pickup, SystemLayoutStyle,
    VoiceLabelDisplay,
};

use crate::renderer::constants::*;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PageSize {
    pub width: f32,
    pub height: f32,
}

impl PageSize {
    pub const A4: Self = Self {
        width: PAGE_A4_WIDTH,
        height: PAGE_A4_HEIGHT,
    };
}

#[derive(Debug, Clone)]
pub struct SystemLayout {
    pub block: BlockStyle,
    pub marker_gap: f32,
    pub pulse_padding: f32,
    pub barline_stroke: f32,
    pub brace_stroke: f32,
    pub voice_label: VoiceLabelDisplay,
    pub pickup: Pickup,
    pub layout: SystemLayoutStyle,
}

#[derive(Debug, Clone)]
pub struct RenderOptions {
    pub encode_font: bool,
    pub page: PageSize,
    pub page_margin: EdgeValues,
    pub system_layout: SystemLayout,
    pub header_layout: BlockStyle,
    pub footer_layout: BlockStyle,
    pub elements: ElementStyles,
}

fn default_header_layout() -> BlockStyle {
    BlockStyle {
        box_style: BoxStyle {
            margin: EdgeValues {
                bottom: DEFAULT_HEADER_MARGIN_BOTTOM,
                ..EdgeValues::default()
            },
            ..BoxStyle::default()
        },
        ..BlockStyle::default()
    }
}

fn default_system_layout() -> SystemLayout {
    SystemLayout {
        block: BlockStyle {
            box_style: BoxStyle {
                margin: EdgeValues {
                    top: DEFAULT_SYSTEM_MARGIN_TOP,
                    bottom: DEFAULT_SYSTEM_MARGIN_BOTTOM,
                    ..EdgeValues::default()
                },
                ..BoxStyle::default()
            },
            ..BlockStyle::default()
        },
        pulse_padding: DEFAULT_PULSE_PADDING,
        marker_gap: DEFAULT_MARKER_GAP,
        barline_stroke: DEFAULT_BARLINE_STROKE,
        brace_stroke: DEFAULT_BRACE_STROKE,
        voice_label: VoiceLabelDisplay::Never,
        pickup: Pickup::Stretch,
        layout: SystemLayoutStyle::Simplified,
    }
}

fn default_element_styles() -> ElementStyles {
    let mut styles = ElementStyles::default();

    styles.title_row.box_style.margin.bottom = TITLE_ROW_MARGIN_BOTTOM;
    styles.author_row.box_style.margin.bottom = AUTHOR_ROW_MARGIN_BOTTOM;
    styles.header.box_style.margin.bottom = HEADER_BOTTOM_MARGIN;
    styles.key.box_style.margin.right = HEADER_KEY_RIGHT_MARGIN;
    styles.time.box_style.margin.right = HEADER_TIME_RIGHT_MARGIN;
    styles.note.box_style.margin.top = NOTE_ROW_MARGIN;
    styles.note.box_style.margin.bottom = NOTE_ROW_MARGIN;
    styles.lyrics.box_style.margin.top = LYRIC_ROW_MARGIN;
    styles.lyrics.box_style.margin.bottom = LYRIC_ROW_MARGIN;

    styles.note.font_size = Some(DEFAULT_NOTE_FONT_SIZE);
    styles.voice_label.box_style.margin.right = DEFAULT_VOICE_LABEL_MARGIN;
    styles.voice_label.font_size = Some(DEFAULT_VOICE_LABEL_FONT_SIZE);
    styles.divider.font_size = Some(DEFAULT_NOTE_FONT_SIZE);
    styles.octave.font_size = Some(DEFAULT_OCTAVE_FONT_SIZE);
    styles.script.font_size = Some(DEFAULT_SUPERSCRIPT_FONT_SIZE);
    styles.note2.font_size = Some(DEFAULT_BRIDGE_FONT_SIZE);
    styles.octave2.font_size = Some(DEFAULT_BRIDGE_OCTAVE_FONT_SIZE);
    styles.lyrics.font_size = Some(DEFAULT_LYRIC_FONT_SIZE);
    styles.title.font_size = Some(DEFAULT_TITLE_FONT_SIZE);
    styles.author.font_size = Some(DEFAULT_NAME_FONT_SIZE);
    styles.composer.font_size = Some(DEFAULT_NAME_FONT_SIZE);
    styles.arranger.font_size = Some(DEFAULT_NAME_FONT_SIZE);
    styles.header.font_size = Some(DEFAULT_META_FONT_SIZE);
    styles.meter.font_size = Some(DEFAULT_META_FONT_SIZE);
    styles.footer.font_size = Some(DEFAULT_FOOTER_FONT_SIZE);
    styles.key.font_size = Some(DEFAULT_MARKER_FONT_SIZE);
    styles.time.font_size = Some(DEFAULT_MARKER_FONT_SIZE);
    styles.key_label.font_size = Some(DEFAULT_MARKER_FONT_SIZE);
    styles.time_label.font_size = Some(DEFAULT_MARKER_FONT_SIZE);
    styles.tempo.font_size = Some(DEFAULT_MARKER_FONT_SIZE);
    styles.bpm.font_size = Some(DEFAULT_MARKER_FONT_SIZE);
    styles.jump.font_size = Some(DEFAULT_MARKER_FONT_SIZE);
    styles.mark.font_size = Some(DEFAULT_MARKER_FONT_SIZE);
    styles.dynamic.font_size = Some(DEFAULT_MARKER_FONT_SIZE);
    styles.volta.font_size = Some(DEFAULT_MARKER_FONT_SIZE);

    styles.note.underline_stroke = Some(DEFAULT_UNDERLINE_STROKE);
    styles.lyrics.underline_stroke = Some(DEFAULT_UNDERLINE_STROKE);

    styles
}

impl Default for RenderOptions {
    fn default() -> Self {
        Self {
            encode_font: true,
            page: PageSize::A4,
            page_margin: EdgeValues::all(DEFAULT_PAGE_MARGIN),
            elements: default_element_styles(),
            system_layout: default_system_layout(),
            header_layout: default_header_layout(),
            footer_layout: BlockStyle::default(),
        }
    }
}

impl RenderOptions {
    pub fn printable_width(&self) -> f32 {
        self.page.width - self.page_margin.left - self.page_margin.right
    }

    pub fn printable_height(&self) -> f32 {
        self.page.height - self.page_margin.top - self.page_margin.bottom
    }

    pub fn apply_directives(&mut self, directives: &HeaderDirective) {
        if let Some(page) = &directives.page {
            if let Some(width) = page.width {
                self.page.width = width;
            }

            if let Some(height) = page.height {
                self.page.height = height;
            }

            self.page_margin.merge(&page.margin);
        }

        for (name, style) in &directives.elements {
            self.elements.insert(name, style.clone());
        }

        if let Some(header) = &directives.header {
            self.header_layout.merge(header);
        }

        if let Some(value) = &directives.system {
            self.system_layout.block.merge(&value.block);

            if let Some(pulse_padding) = value.pulse_padding {
                self.system_layout.pulse_padding = pulse_padding;
            }

            if let Some(marker_gap) = value.marker_gap {
                self.system_layout.marker_gap = marker_gap;
            }

            if let Some(barline_stroke) = value.barline_stroke {
                self.system_layout.barline_stroke = barline_stroke;
            }

            if let Some(brace_stroke) = value.brace_stroke {
                self.system_layout.brace_stroke = brace_stroke;
            }

            if let Some(voice_label) = value.voice_label {
                self.system_layout.voice_label = voice_label;
            }

            if let Some(pickup) = value.pickup {
                self.system_layout.pickup = pickup;
            }

            if let Some(layout) = value.layout {
                self.system_layout.layout = layout;
            }
        }

        if let Some(footer) = &directives.footer {
            self.footer_layout.merge(footer);
        }
    }
}

macro_rules! define_element_styles {
    ($($name:literal => $field:ident),* $(,)?) => {
        #[derive(Debug, Clone, Default)]
        pub struct ElementStyles {
            $(pub $field: ElementStyle,)*
            pub custom: BTreeMap<String, ElementStyle>,
        }

        impl ElementStyles {
            pub const NAMES: &[&str] = &[$($name),*];

            pub fn get(&self, name: &str) -> Option<&ElementStyle> {
                match name {
                    $($name => Some(&self.$field),)*
                    _ => self.custom.get(name),
                }
            }

            fn insert(&mut self, name: &str, style: ElementStyle) {
                match name {
                    $($name => self.$field.merge(&style),)*
                    _ => {
                        self.custom.entry(name.to_string()).or_default().merge(&style);
                    }
                }
            }
        }
    };
}

define_element_styles! {
    "title-text" => title,
    "author-text" => author,
    "composer-text" => composer,
    "arranger-text" => arranger,
    "header-text" => header,
    "title-row" => title_row,
    "author-row" => author_row,
    "key-text" => key,
    "time-text" => time,
    "meter-text" => meter,
    "note-text" => note,
    "voice-label" => voice_label,
    "octave-text" => octave,
    "superscript-text" => script,
    "bridge-text" => note2,
    "bridge-octave-text" => octave2,
    "lyrics-text" => lyrics,
    "divider-text" => divider,
    "footer-text" => footer,
    "key-label" => key_label,
    "time-label" => time_label,
    "tempo-label" => tempo,
    "bpm-label" => bpm,
    "jump-label" => jump,
    "mark-label" => mark,
    "dynamic-label" => dynamic,
    "volta-label" => volta,
}

#[cfg(test)]
mod tests {
    use super::ElementStyles;
    use voxalfa_core::ast::directives::STYLE_ELEMENTS;

    #[test]
    fn test_element_style_integrity() {
        assert_eq!(ElementStyles::NAMES, STYLE_ELEMENTS);
    }
}
