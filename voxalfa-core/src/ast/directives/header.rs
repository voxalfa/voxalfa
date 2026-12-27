use std::collections::BTreeMap;

use semver::{Version, VersionReq};

use crate::{
    SUPPORTED_VERSION,
    ast::{
        parser::Parser,
        symbols::{FieldAssign, ScopeId, SymbolId},
    },
    diagnostics::types::DiagnosticKind,
    ts_utils::{node_types, types::AssignmentData},
};

use super::{
    row::{Row, parse_row},
    style::{BlockStyle, BoxStyle, EdgeValues, ElementStyle, parse_block_style, parse_style},
    utils::{AssignmentContext, Choice, invalid_directive, resolve_assignment},
};

#[derive(Debug, Default)]
pub struct FileDirective {
    pub sid: ScopeId,
    pub toolchain: Option<String>,
    pub fields: BTreeMap<String, SymbolId>,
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
    pub verses: Option<VersesDirective>,
    pub voice: Option<VoiceDirective>,
    pub midi: Option<MidiDirective>,
    pub rows: Vec<Row>,
    pub extra_rows: Vec<Row>,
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
            "verses" => self.verses = parse_verses(context, &data),
            "voice" => self.voice = parse_voice(context, &data),
            "midi" => self.midi = parse_midi(context, &data),
            "header-row" if let Some(row) = parse_row(context, &data, "header-row") => {
                self.rows.push(row);
            }
            "extra-row" if let Some(row) = parse_row(context, &data, "extra-row") => {
                self.extra_rows.push(row);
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
            if let Some(existing) = self.elements.get_mut(&name) {
                existing.merge(&style);
            } else {
                self.elements.insert(name, style);
            }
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
    pub sid: ScopeId,
    pub width: Option<f32>,
    pub height: Option<f32>,
    pub margin: EdgeValues,
    pub fields: BTreeMap<String, SymbolId>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SystemStyle {
    pub sid: ScopeId,
    pub block: BlockStyle,
    pub pulse_padding: Option<f32>,
    pub marker_gap: Option<f32>,
    pub barline_stroke: Option<f32>,
    pub voice_label: Option<VoiceLabelDisplay>,
    pub brace_stroke: Option<f32>,
    pub pickup: Option<Pickup>,
    pub layout: Option<SystemLayoutStyle>,
    pub fields: BTreeMap<String, SymbolId>,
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

impl Choice for SystemLayoutStyle {
    const ERROR: &'static str = "invalid system layout";

    fn parse_choice(value: &str) -> Option<Self> {
        match value {
            "classic" => Some(Self::Classic),
            "simplified" => Some(Self::Simplified),
            _ => None,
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

impl Choice for Pickup {
    const ERROR: &'static str = "invalid pickup value";

    fn parse_choice(value: &str) -> Option<Self> {
        match value {
            "stretch" => Some(Self::Stretch),
            "offset" => Some(Self::Offset),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum VoiceLabelDisplay {
    #[default]
    Never,
    Once,
    Always,
}

impl VoiceLabelDisplay {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Never => "never",
            Self::Once => "once",
            Self::Always => "always",
        }
    }
}

impl Choice for VoiceLabelDisplay {
    const ERROR: &'static str = "invalid voice label display";

    fn parse_choice(value: &str) -> Option<Self> {
        match value {
            "never" => Some(Self::Never),
            "once" => Some(Self::Once),
            "always" => Some(Self::Always),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct TempoStyle {
    pub sid: ScopeId,
    pub value: f32,
    pub text: String,
    pub style: Option<String>,
    pub fields: BTreeMap<String, SymbolId>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct KeyStyle {
    pub sid: ScopeId,
    pub prefix: Option<String>,
    pub label_style: Option<String>,
    pub bridge_tone: Option<bool>,
    pub fields: BTreeMap<String, SymbolId>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct VersesDirective {
    pub sid: ScopeId,
    pub include: Vec<usize>,
    pub fields: BTreeMap<String, SymbolId>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct VoiceDirective {
    pub sid: ScopeId,
    pub include: Vec<usize>,
    pub names: Vec<String>,
    pub lead: Option<usize>,
    pub fields: BTreeMap<String, SymbolId>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct MidiDirective {
    pub sid: ScopeId,
    pub staccato: Option<f32>,
    pub fermata: Option<f32>,
    pub marcato: Option<f32>,
    pub ppp: Option<f32>,
    pub pp: Option<f32>,
    pub p: Option<f32>,
    pub mp: Option<f32>,
    pub mf: Option<f32>,
    pub f: Option<f32>,
    pub ff: Option<f32>,
    pub fff: Option<f32>,
    pub fields: BTreeMap<String, SymbolId>,
}

fn parse_file(parser: &mut Parser, data: &AssignmentData) -> Option<FileDirective> {
    let node = data.value_node;

    if node.kind_id() != node_types::KV_ASSIGNMENTS {
        invalid_directive(parser, node.range(), "file", "expected file fields");
        return None;
    }

    let mut file = FileDirective {
        sid: data.scope_id,
        ..FileDirective::default()
    };

    for assignment in node.named_children(&mut node.walk()) {
        if assignment.kind_id() != node_types::PARAMETER_ASSIGNMENT {
            continue;
        }

        let assignment = resolve_assignment(parser, assignment)?;
        let value_range = assignment.value_node.range();
        let fields = &mut file.fields;
        let mut ctx = AssignmentContext::new(parser, &assignment, "file", data.scope_id);

        match assignment.key.as_str() {
            "toolchain" if let Some(toolchain) = ctx.parse::<String>() => {
                let required = VersionReq::parse(SUPPORTED_VERSION)
                    .expect("invalid required version definition");

                let parsed = Version::parse(toolchain.value.trim());

                if parsed.is_err() || parsed.is_ok_and(|v| !required.matches(&v)) {
                    parser.reporter.error(
                        value_range,
                        DiagnosticKind::UnsupportedVersion(toolchain.value.clone()),
                    );
                    parser.abort();
                } else {
                    ctx.record(fields, &toolchain);
                    file.toolchain = Some(toolchain.value);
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
        sid: data.scope_id,
        margin: EdgeValues::unset(),
        ..PageStyle::default()
    };

    for assignment in node.named_children(&mut node.walk()) {
        if assignment.kind_id() != node_types::PARAMETER_ASSIGNMENT {
            continue;
        }

        let assignment = resolve_assignment(parser, assignment)?;
        let fields = &mut style.fields;
        let mut ctx = AssignmentContext::new(parser, &assignment, "page", data.scope_id);

        match assignment.key.as_str() {
            "width" => ctx.assign_number(fields, &mut style.width),
            "height" => ctx.assign_number(fields, &mut style.height),
            _ => ctx.apply_margin_modifier(fields, &mut style.margin),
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
        sid: data.scope_id,
        block: BlockStyle {
            box_style: BoxStyle::unset(),
            ..BlockStyle::default()
        },
        ..SystemStyle::default()
    };

    for assignment in node.named_children(&mut node.walk()) {
        if assignment.kind_id() != node_types::PARAMETER_ASSIGNMENT {
            continue;
        }

        let assignment = resolve_assignment(parser, assignment)?;
        let fields = &mut style.fields;
        let block = &mut style.block;
        let mut ctx = AssignmentContext::new(parser, &assignment, "system", data.scope_id);

        match assignment.key.as_str() {
            "pulse-padding" => ctx.assign::<f32>(fields, &mut style.pulse_padding),
            "marker-gap" => ctx.assign::<f32>(fields, &mut style.marker_gap),
            "barline-stroke" => ctx.assign_number(fields, &mut style.barline_stroke),
            "brace-stroke" => ctx.assign_number(fields, &mut style.brace_stroke),
            "voice-label" => ctx.assign_choice(fields, &mut style.voice_label),
            "pickup" => ctx.assign_choice(fields, &mut style.pickup),
            "layout" => ctx.assign_choice(fields, &mut style.layout),
            _ => ctx.apply_box_modifier(block),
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

    let mut value = None;
    let mut text = None;
    let mut style = None;
    let mut fields = BTreeMap::new();

    for assignment in node.named_children(&mut node.walk()) {
        if assignment.kind_id() != node_types::PARAMETER_ASSIGNMENT {
            continue;
        }

        let assignment = resolve_assignment(parser, assignment)?;
        let mut ctx = AssignmentContext::new(parser, &assignment, "tempo", data.scope_id);

        match assignment.key.as_str() {
            "value" => ctx.assign_number(&mut fields, &mut value),
            "text" => ctx.assign(&mut fields, &mut text),
            "style" => ctx.assign(&mut fields, &mut style),
            _ => ctx.invalid_key(),
        }
    }

    let Some(value) = value else {
        invalid_directive(parser, data.value_range, "tempo", "missing 'value' field");
        return None;
    };

    let Some(text) = text else {
        invalid_directive(parser, data.value_range, "tempo", "missing 'text' field");
        return None;
    };

    Some(TempoStyle {
        sid: data.scope_id,
        value,
        text,
        style,
        fields,
    })
}

fn parse_verses(parser: &mut Parser, data: &AssignmentData) -> Option<VersesDirective> {
    let node = data.value_node;

    if node.kind_id() != node_types::KV_ASSIGNMENTS {
        invalid_directive(parser, node.range(), "verses", "expected verses fields");
        return None;
    }

    let mut include = None;
    let mut fields = BTreeMap::new();

    for assignment in node.named_children(&mut node.walk()) {
        if assignment.kind_id() != node_types::PARAMETER_ASSIGNMENT {
            continue;
        }

        let assignment = resolve_assignment(parser, assignment)?;
        let mut ctx = AssignmentContext::new(parser, &assignment, "verses", data.scope_id);

        match assignment.key.as_str() {
            "include" if assignment.value_node.kind_id() == node_types::BOOLEAN => {
                if let Some(value) = ctx.parse::<bool>() {
                    if value.value {
                        ctx.invalid_value("expected false or number list");
                    } else {
                        ctx.record(&mut fields, &value);
                        include = Some(Vec::new());
                    }
                }
            }
            "include" if let Some(value) = ctx.parse::<Vec<_>>() => {
                ctx.record(&mut fields, &value);
                include = Some(value.value.iter().map(|item| item.value).collect());
            }
            _ => ctx.invalid_key(),
        }
    }

    if let Some(include) = include {
        Some(VersesDirective {
            sid: data.scope_id,
            include,
            fields,
        })
    } else {
        invalid_directive(
            parser,
            data.value_range,
            "verses",
            "missing 'include' field",
        );
        None
    }
}

fn parse_voice(parser: &mut Parser, data: &AssignmentData) -> Option<VoiceDirective> {
    let node = data.value_node;

    if node.kind_id() != node_types::KV_ASSIGNMENTS {
        invalid_directive(parser, node.range(), "voice", "expected voice fields");
        return None;
    }

    let mut include = None;
    let mut names = Vec::new();
    let mut lead = None;
    let mut fields = BTreeMap::new();

    for assignment in node.named_children(&mut node.walk()) {
        if assignment.kind_id() != node_types::PARAMETER_ASSIGNMENT {
            continue;
        }

        let assignment = resolve_assignment(parser, assignment)?;
        let mut ctx = AssignmentContext::new(parser, &assignment, "voice", data.scope_id);

        match assignment.key.as_str() {
            "include" if let Some(value) = ctx.parse::<Vec<_>>() => {
                ctx.record(&mut fields, &value);
                include = Some(value.value.iter().map(|item| item.value).collect());
            }
            "names" if let Some(value) = ctx.parse::<Vec<_>>() => {
                ctx.record(&mut fields, &value);
                names = value.value.into_iter().map(|item| item.value).collect();
            }
            "lead" if let Some(value) = ctx.parse::<usize>() => {
                ctx.record(&mut fields, &value);
                lead = Some(value.value);
            }
            _ => ctx.invalid_key(),
        }
    }

    if let Some(include) = include {
        Some(VoiceDirective {
            sid: data.scope_id,
            include,
            names,
            lead,
            fields,
        })
    } else {
        invalid_directive(
            parser,
            data.value_range,
            "voice",
            "missing 'include' field",
        );
        None
    }
}

fn parse_midi(parser: &mut Parser, data: &AssignmentData) -> Option<MidiDirective> {
    let node = data.value_node;

    if node.kind_id() != node_types::KV_ASSIGNMENTS {
        invalid_directive(parser, node.range(), "midi", "expected midi fields");
        return None;
    }

    let mut midi = MidiDirective {
        sid: data.scope_id,
        ..MidiDirective::default()
    };

    for assignment in node.named_children(&mut node.walk()) {
        if assignment.kind_id() != node_types::PARAMETER_ASSIGNMENT {
            continue;
        }

        let assignment = resolve_assignment(parser, assignment)?;
        let fields = &mut midi.fields;
        let mut ctx = AssignmentContext::new(parser, &assignment, "midi", data.scope_id);

        match assignment.key.as_str() {
            "staccato" => ctx.assign(fields, &mut midi.staccato),
            "fermata" => ctx.assign(fields, &mut midi.fermata),
            "marcato" => ctx.assign(fields, &mut midi.marcato),
            "ppp" => ctx.assign(fields, &mut midi.ppp),
            "pp" => ctx.assign(fields, &mut midi.pp),
            "p" => ctx.assign(fields, &mut midi.p),
            "mp" => ctx.assign(fields, &mut midi.mp),
            "mf" => ctx.assign(fields, &mut midi.mf),
            "f" => ctx.assign(fields, &mut midi.f),
            "ff" => ctx.assign(fields, &mut midi.ff),
            "fff" => ctx.assign(fields, &mut midi.fff),
            _ => ctx.invalid_key(),
        }
    }

    Some(midi)
}

fn parse_key(parser: &mut Parser, data: &AssignmentData) -> Option<KeyStyle> {
    let node = data.value_node;

    if node.kind_id() != node_types::KV_ASSIGNMENTS {
        invalid_directive(parser, node.range(), "key", "expected key style fields");
        return None;
    }

    let mut key_style = KeyStyle {
        sid: data.scope_id,
        ..KeyStyle::default()
    };

    for assignment in node.named_children(&mut node.walk()) {
        if assignment.kind_id() != node_types::PARAMETER_ASSIGNMENT {
            continue;
        }

        let assignment = resolve_assignment(parser, assignment)?;
        let fields = &mut key_style.fields;
        let mut ctx = AssignmentContext::new(parser, &assignment, "key", data.scope_id);

        match assignment.key.as_str() {
            "prefix" => ctx.assign(fields, &mut key_style.prefix),
            "label-style" => ctx.assign(fields, &mut key_style.label_style),
            "bridge-tone" => ctx.assign(fields, &mut key_style.bridge_tone),
            _ => ctx.invalid_key(),
        }
    }

    Some(key_style)
}
