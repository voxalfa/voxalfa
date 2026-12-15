use std::collections::BTreeMap;

use semver::{Version, VersionReq};

use crate::{
    SUPPORTED_VERSION,
    ast::{parser::Parser, symbols::FieldAssign},
    diagnostics::types::DiagnosticKind,
    ts_utils::{node_types, types::AssignmentData},
};

use super::{
    row::{Row, parse_row},
    style::{BlockStyle, EdgeValues, ElementStyle, parse_block_style, parse_style},
    utils::{AssignmentContext, invalid_directive, resolve_assignment},
};

#[derive(Debug, Default)]
pub struct FileDirective {
    pub toolchain: Option<String>,
}

#[derive(Debug, Default)]
pub struct HeaderDirective {
    pub file: Option<FileDirective>,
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
            "file" => self.file = parse_file(context, &data),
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

#[derive(Debug, Clone, Default, PartialEq)]
pub struct PageStyle {
    pub width: Option<f32>,
    pub height: Option<f32>,
    pub margin: EdgeValues,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SystemStyle {
    pub block: BlockStyle,
    pub pulse_padding: Option<f32>,
    pub marker_gap: Option<f32>,
    pub barline_stroke: Option<f32>,
    pub brace_stroke: Option<f32>,
    pub pickup: Option<Pickup>,
    pub layout: Option<SystemLayoutStyle>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum SystemLayoutStyle {
    #[default]
    Classic,
    Simplified,
}

impl SystemLayoutStyle {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Classic => "classic",
            Self::Simplified => "simplified",
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum Pickup {
    #[default]
    Stretch,
    Offset,
}

impl Pickup {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Stretch => "stretch",
            Self::Offset => "offset",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct TempoStyle {
    pub value: f32,
    pub text: String,
    pub style: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct KeyStyle {
    pub prefix: Option<String>,
    pub label_style: Option<String>,
    pub bridge_tone: Option<bool>,
}

fn parse_file(parser: &mut Parser, data: &AssignmentData) -> Option<FileDirective> {
    let node = data.value_node;

    if node.kind_id() != node_types::KV_ASSIGNMENTS {
        invalid_directive(parser, node.range(), "file", "expected file fields");
        return None;
    }

    let mut file = FileDirective::default();

    for assignment in node.named_children(&mut node.walk()) {
        if assignment.kind_id() != node_types::PARAMETER_ASSIGNMENT {
            continue;
        }

        let assignment = resolve_assignment(parser, assignment)?;
        let value_range = assignment.value_node.range();
        let mut ctx = AssignmentContext::new(parser, &assignment, "file", data.scope_id);

        match assignment.key.as_str() {
            "toolchain" if let Some(toolchain) = ctx.parse::<String>() => {
                let required = VersionReq::parse(SUPPORTED_VERSION)
                    .expect("invalid required version definition");

                let parsed = Version::parse(toolchain.trim());

                if parsed.is_err() || parsed.is_ok_and(|v| !required.matches(&v)) {
                    parser.reporter.error(
                        value_range,
                        DiagnosticKind::UnsupportedVersion(toolchain.clone()),
                    );
                    parser.abort();
                } else {
                    file.toolchain = Some(toolchain);
                }
            }
            _ => ctx.invalid_key(),
        }
    }

    Some(file)
}

fn parse_page_style(parser: &mut Parser, data: &AssignmentData) -> Option<PageStyle> {
    let node = data.value_node;

    if node.kind_id() != node_types::KV_ASSIGNMENTS {
        invalid_directive(parser, node.range(), "page", "expected style assignments");
        return None;
    }

    let mut style = PageStyle {
        margin: EdgeValues::unset(),
        ..PageStyle::default()
    };

    for assignment in node.named_children(&mut node.walk()) {
        if assignment.kind_id() != node_types::PARAMETER_ASSIGNMENT {
            continue;
        }

        let assignment = resolve_assignment(parser, assignment)?;
        let mut ctx = AssignmentContext::new(parser, &assignment, "page", data.scope_id);

        match assignment.key.as_str() {
            "width" => style.width = ctx.parse_number(),
            "height" => style.height = ctx.parse_number(),
            _ => {
                let _ = ctx.apply_margin_modifier(&mut style.margin);
            }
        }
    }

    Some(style)
}

fn parse_system_style(parser: &mut Parser, data: &AssignmentData) -> Option<SystemStyle> {
    let node = data.value_node;

    if node.kind_id() != node_types::KV_ASSIGNMENTS {
        invalid_directive(parser, node.range(), "system", "expected style assignments");
        return None;
    }

    let mut style = SystemStyle {
        block: BlockStyle {
            margin: EdgeValues::unset(),
            padding: EdgeValues::unset(),
            center: None,
        },
        ..SystemStyle::default()
    };

    for assignment in node.named_children(&mut node.walk()) {
        if assignment.kind_id() != node_types::PARAMETER_ASSIGNMENT {
            continue;
        }

        let assignment = resolve_assignment(parser, assignment)?;
        let mut ctx = AssignmentContext::new(parser, &assignment, "system", data.scope_id);

        match assignment.key.as_str() {
            "pulse-padding" => style.pulse_padding = ctx.parse::<f32>(),
            "marker-gap" => style.marker_gap = ctx.parse::<f32>(),
            "barline-stroke" => style.barline_stroke = ctx.parse_number(),
            "brace-stroke" => style.brace_stroke = ctx.parse_number(),
            "pickup" if let Some(value) = ctx.parse::<String>() => match value.as_str() {
                "offset" => style.pickup = Some(Pickup::Offset),
                "stretch" => style.pickup = Some(Pickup::Stretch),
                _ => ctx.invalid_value("invalid pickup value"),
            },
            "layout" if let Some(value) = ctx.parse::<String>() => match value.as_str() {
                "classic" => style.layout = Some(SystemLayoutStyle::Classic),
                "simplified" => style.layout = Some(SystemLayoutStyle::Simplified),
                _ => ctx.invalid_value("invalid system layout"),
            },
            _ => {
                let _ = ctx.apply_box_modifier(&mut style.block.margin, &mut style.block.padding);
            }
        }
    }

    Some(style)
}

fn parse_tempo(parser: &mut Parser, data: &AssignmentData) -> Option<TempoStyle> {
    let node = data.value_node;

    if node.kind_id() != node_types::KV_ASSIGNMENTS {
        invalid_directive(parser, node.range(), "tempo", "expected tempo style fields");
        return None;
    }

    let mut tempo = TempoStyle::default();
    let mut value = None;
    let mut text = None;

    for assignment in node.named_children(&mut node.walk()) {
        if assignment.kind_id() != node_types::PARAMETER_ASSIGNMENT {
            continue;
        }

        let assignment = resolve_assignment(parser, assignment)?;
        let mut ctx = AssignmentContext::new(parser, &assignment, "tempo", data.scope_id);

        match assignment.key.as_str() {
            "value" => value = ctx.parse_number(),
            "text" => text = ctx.parse(),
            "style" => tempo.style = ctx.parse(),
            _ => ctx.invalid_key(),
        }
    }

    if let Some(value) = value {
        if let Some(text) = text {
            tempo.value = value;
            tempo.text = text;

            return Some(tempo);
        } else {
            invalid_directive(parser, data.value_range, "tempo", "missing 'text' field");
        }
    } else {
        invalid_directive(parser, data.value_range, "tempo", "missing 'value' field");
    }

    None
}

fn parse_key(parser: &mut Parser, data: &AssignmentData) -> Option<KeyStyle> {
    let node = data.value_node;

    if node.kind_id() != node_types::KV_ASSIGNMENTS {
        invalid_directive(parser, node.range(), "key", "expected key style fields");
        return None;
    }

    let mut key_style = KeyStyle::default();

    for assignment in node.named_children(&mut node.walk()) {
        if assignment.kind_id() != node_types::PARAMETER_ASSIGNMENT {
            continue;
        }

        let assignment = resolve_assignment(parser, assignment)?;
        let mut ctx = AssignmentContext::new(parser, &assignment, "key", data.scope_id);

        match assignment.key.as_str() {
            "prefix" => key_style.prefix = ctx.parse(),
            "label-style" => key_style.label_style = ctx.parse(),
            "bridge-tone" => key_style.bridge_tone = ctx.parse(),
            _ => ctx.invalid_key(),
        }
    }

    Some(key_style)
}
