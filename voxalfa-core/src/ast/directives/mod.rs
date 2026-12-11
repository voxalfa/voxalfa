mod row;
mod style;
mod template;

pub use row::{Row, RowCell, parse_row};
pub use style::{
    BlockStyle, EdgeValues, ElementStyle, FontStretch, PageStyle, Pickup, SystemStyle, TempoStyle,
};
pub use template::{Template, TemplateField, TemplatePart};

use std::collections::BTreeMap;

use crate::{
    ast::{
        directives::style::{KeyStyle, parse_key, parse_tempo},
        parser::Parser,
        symbols::{Field, FieldAssign},
    },
    diagnostics::types::DiagnosticKind,
    ts_utils::types::AssignmentData,
};

use style::{parse_block_style, parse_page_style, parse_style, parse_system_style};

pub const STYLE_ELEMENTS: &[&str] = &[
    "title-text",
    "author-text",
    "composer-text",
    "arranger-text",
    "header-text",
    "title-row",
    "author-row",
    "key-text",
    "time-text",
    "meter-text",
    "note-text",
    "octave-text",
    "lyrics-text",
    "divider-text",
    "footer-text",
    "key-label",
    "time-label",
    "tempo-label",
    "bpm-label",
    "jump-label",
    "mark-label",
    "dynamic-label",
    "volta-label",
];

#[derive(Debug, Default)]
pub struct HeaderDirective {
    pub version: Field<String>,
    pub page: Option<PageStyle>,
    pub header: Option<BlockStyle>,
    pub system: Option<SystemStyle>,
    pub footer: Option<BlockStyle>,
    pub tempo: Vec<TempoStyle>,
    pub key: Option<KeyStyle>,
    pub rows: Vec<Row>,
    pub footer_rows: Vec<Row>,
    pub elements: BTreeMap<String, ElementStyle>,
}

impl FieldAssign for HeaderDirective {
    fn assign_field(&mut self, data: AssignmentData, context: &mut Parser) {
        match data.key_name.as_str() {
            "version" => context.assign_field(data, &mut self.version),
            "page" => self.page = parse_page_style(context, &data),
            "header" => self.header = parse_block_style(context, &data),
            "system" => self.system = parse_system_style(context, &data),
            "footer" => self.footer = parse_block_style(context, &data),
            "style" => self.assign_style(data, context),
            "tempo" => self.assign_tempo(data, context),
            "key" => self.key = parse_key(context, &data),
            "header-row" if let Some(row) = parse_row(context, &data, "header-row") => {
                self.rows.push(row);
            }
            "footer-row" if let Some(row) = parse_row(context, &data, "footer-row") => {
                self.footer_rows.push(row);
            }
            _ => {
                context.reporter.error(
                    data.full_range,
                    DiagnosticKind::UnknownDirective(data.key_name),
                );
            }
        }
    }
}

impl HeaderDirective {
    fn assign_style(&mut self, data: AssignmentData, context: &mut Parser) {
        let parsed = parse_style(context, &data);

        if let Some((name, style)) = parsed {
            self.elements.insert(name, style);
        }
    }

    fn assign_tempo(&mut self, data: AssignmentData, context: &mut Parser) {
        let parsed = parse_tempo(context, &data);

        if let Some(tempo) = parsed {
            self.tempo.push(tempo);
        }
    }
}
