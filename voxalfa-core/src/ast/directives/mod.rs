mod row;
mod style;
mod template;

pub use row::{Row, RowCell, parse_row};
pub use style::{
    BlockStyle, EdgeValues, ElementStyle, FontStretch, PageStyle, SystemStyle, TempoStyle,
};
pub use template::{Template, TemplateField, TemplatePart};

use std::collections::BTreeMap;

use crate::{
    ast::{
        directives::style::parse_tempo,
        parser::Parser,
        symbols::{Field, FieldAssign, SymbolKind, SymbolRef},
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
    "header-row",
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

#[derive(Debug, Clone, Copy)]
enum BlockTarget {
    Header,
    Footer,
}

#[derive(Debug, Default)]
pub struct HeaderDirective {
    pub version: Field<String>,
    pub page: Field<PageStyle>,
    pub header: Field<BlockStyle>,
    pub system: Field<SystemStyle>,
    pub footer: Field<BlockStyle>,
    pub tempo: Vec<TempoStyle>,
    pub rows: Vec<Row>,
    pub footer_rows: Vec<Row>,
    pub elements: BTreeMap<String, SymbolRef<ElementStyle>>,
}

impl FieldAssign for HeaderDirective {
    fn assign_field(&mut self, data: AssignmentData, context: &mut Parser) {
        match data.key_name.as_str() {
            "version" => context.assign_field(data, &mut self.version),
            "page" => self.assign_page(data, context),
            "header" => self.assign_block(data, context, BlockTarget::Header),
            "system" => self.assign_system(data, context),
            "footer" => self.assign_block(data, context, BlockTarget::Footer),
            "style" => self.assign_style(data, context),
            "tempo" => self.assign_tempo(data, context),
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
    fn assign_page(&mut self, data: AssignmentData, context: &mut Parser) {
        let parsed = parse_page_style(context, &data);

        if let Some(style) = parsed {
            let sid = context
                .tree
                .add_symbol(SymbolKind::Token, data.value_range, data.scope_id);

            self.page = Some(SymbolRef { sid, value: style });
        }
    }

    fn assign_system(&mut self, data: AssignmentData, context: &mut Parser) {
        let parsed = parse_system_style(context, &data);

        if let Some(style) = parsed {
            let sid = context
                .tree
                .add_symbol(SymbolKind::Token, data.value_range, data.scope_id);

            self.system = Some(SymbolRef { sid, value: style });
        }
    }

    fn assign_block(&mut self, data: AssignmentData, context: &mut Parser, target: BlockTarget) {
        let parsed = parse_block_style(context, &data);

        if let Some(style) = parsed {
            let sid = context
                .tree
                .add_symbol(SymbolKind::Token, data.value_range, data.scope_id);
            let value = SymbolRef { sid, value: style };

            match target {
                BlockTarget::Header => self.header = Some(value),
                BlockTarget::Footer => self.footer = Some(value),
            }
        }
    }

    fn assign_style(&mut self, data: AssignmentData, context: &mut Parser) {
        let parsed = parse_style(context, &data);

        if let Some((name, style)) = parsed {
            let sid = context
                .tree
                .add_symbol(SymbolKind::Token, data.value_range, data.scope_id);

            self.elements.insert(name, SymbolRef { sid, value: style });
        }
    }

    fn assign_tempo(&mut self, data: AssignmentData, context: &mut Parser) {
        let parsed = parse_tempo(context, &data);

        if let Some(tempo) = parsed {
            self.tempo.push(tempo);
        }
    }
}
