use tree_sitter::Node;

use crate::{
    ast::{parser::Parser, symbols::ScopeId},
    diagnostics::types::DiagnosticKind,
    ts_utils::{node_types, parsing::ParseNode, range::Range, types::AssignmentData},
};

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
    "bridge-text",
    "bridge-octave-text",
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

struct AssignmentContext<'a, 'b, 'c> {
    parser: &'a mut Parser<'b>,
    assignment: &'a StyleAssignment<'c>,
    name: &'a str,
    scope_id: ScopeId,
}

impl<'a, 'b, 'c> AssignmentContext<'a, 'b, 'c> {
    fn new(
        parser: &'a mut Parser<'b>,
        assignment: &'a StyleAssignment<'c>,
        name: &'a str,
        scope_id: ScopeId,
    ) -> Self {
        Self {
            parser,
            assignment,
            name,
            scope_id,
        }
    }

    fn parse<T: ParseNode>(&mut self) -> Option<T> {
        self.parser
            .parse_node(self.assignment.value_node, self.scope_id)
    }

    fn parse_number(&mut self) -> Option<f32> {
        let value = self.parse::<f32>()?;

        if value == 0.0 {
            self.invalid_value("value must be non-zero");
            return None;
        }

        Some(value)
    }

    fn invalid_key(&mut self) {
        let message = self.assignment.key.clone();

        invalid_directive(
            self.parser,
            self.assignment.key_node.range(),
            self.name,
            &message,
        );
    }

    fn invalid_value(&mut self, message: &str) {
        invalid_directive(
            self.parser,
            self.assignment.value_node.range(),
            self.name,
            message,
        );
    }

    fn apply_box_modifier(
        &mut self,
        margin: &mut EdgeValues,
        padding: &mut EdgeValues,
    ) -> Option<()> {
        let value = self.parse::<f32>()?;
        let key = self.assignment.key.clone();
        let (kind, side) = split_key(&key);

        let edges = match kind {
            "margin" => margin,
            "padding" => padding,
            _ => {
                self.invalid_key();
                return None;
            }
        };

        self.apply_edges(side, edges, value)
    }

    fn apply_margin_modifier(&mut self, margin: &mut EdgeValues) -> Option<()> {
        let value = self.parse::<f32>()?;
        let key = self.assignment.key.clone();
        let (kind, side) = split_key(&key);

        if kind != "margin" {
            self.invalid_key();
            return None;
        }

        self.apply_edges(side, margin, value)
    }

    fn apply_edges(
        &mut self,
        side: Option<&str>,
        edges: &mut EdgeValues,
        value: f32,
    ) -> Option<()> {
        match side {
            None => *edges = EdgeValues::all(value),
            Some("top") => edges.top = value,
            Some("right") => edges.right = value,
            Some("bottom") => edges.bottom = value,
            Some("left") => edges.left = value,
            Some("x") => {
                edges.left = value;
                edges.right = value;
            }
            Some("y") => {
                edges.top = value;
                edges.bottom = value;
            }
            _ => {
                self.invalid_key();
                return None;
            }
        }

        Some(())
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct EdgeValues {
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub left: f32,
}

impl EdgeValues {
    pub fn all(value: f32) -> Self {
        Self {
            top: value,
            right: value,
            bottom: value,
            left: value,
        }
    }

    pub fn unset() -> Self {
        Self::all(f32::NAN)
    }

    pub fn merge(&mut self, patch: &Self) {
        let edges = [
            (&mut self.top, patch.top),
            (&mut self.right, patch.right),
            (&mut self.bottom, patch.bottom),
            (&mut self.left, patch.left),
        ];

        for (target, value) in edges {
            if !value.is_nan() {
                *target = value;
            }
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum FontStretch {
    UltraCondensed,
    ExtraCondensed,
    Condensed,
    SemiCondensed,
    #[default]
    Normal,
    SemiExpanded,
    Expanded,
    ExtraExpanded,
    UltraExpanded,
}

impl FontStretch {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "ultra-condensed" => Some(Self::UltraCondensed),
            "extra-condensed" => Some(Self::ExtraCondensed),
            "condensed" => Some(Self::Condensed),
            "semi-condensed" => Some(Self::SemiCondensed),
            "normal" => Some(Self::Normal),
            "semi-expanded" => Some(Self::SemiExpanded),
            "expanded" => Some(Self::Expanded),
            "extra-expanded" => Some(Self::ExtraExpanded),
            "ultra-expanded" => Some(Self::UltraExpanded),
            _ => None,
        }
    }

    pub fn rank(self) -> u8 {
        match self {
            Self::UltraCondensed => 0,
            Self::ExtraCondensed => 1,
            Self::Condensed => 2,
            Self::SemiCondensed => 3,
            Self::Normal => 4,
            Self::SemiExpanded => 5,
            Self::Expanded => 6,
            Self::ExtraExpanded => 7,
            Self::UltraExpanded => 8,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct ElementStyle {
    pub font_family: Option<String>,
    pub font_size: Option<f32>,
    pub font_weight: Option<u16>,
    pub font_stretch: Option<FontStretch>,
    pub italic: Option<bool>,
    pub color: Option<String>,
    pub underline_stroke: Option<f32>,
    pub underline_gap: Option<f32>,
    pub margin: EdgeValues,
    pub padding: EdgeValues,
    pub line_gap: Option<f32>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct BlockStyle {
    pub margin: EdgeValues,
    pub padding: EdgeValues,
    pub center: Option<bool>,
}

impl ElementStyle {
    pub fn top(&self) -> f32 {
        self.margin.top + self.padding.top
    }

    pub fn right(&self) -> f32 {
        self.margin.right + self.padding.right
    }

    pub fn bottom(&self) -> f32 {
        self.margin.bottom + self.padding.bottom
    }

    pub fn left(&self) -> f32 {
        self.margin.left + self.padding.left
    }

    pub fn x_space(&self) -> f32 {
        self.left() + self.right()
    }

    pub fn y_space(&self) -> f32 {
        self.top() + self.bottom()
    }

    pub fn gap_to(&self, next: &Self) -> f32 {
        self.right() + next.left()
    }

    pub fn size(&self, default: f32) -> f32 {
        self.font_size.unwrap_or(default)
    }

    pub fn underline(&self, default: f32) -> f32 {
        self.underline_stroke.unwrap_or(default)
    }

    pub fn underline_gap(&self, default: f32) -> f32 {
        self.underline_gap.unwrap_or(default)
    }

    pub fn merge(&mut self, patch: &Self) {
        merge_option(&mut self.font_family, &patch.font_family);
        merge_option(&mut self.font_size, &patch.font_size);
        merge_option(&mut self.font_weight, &patch.font_weight);
        merge_option(&mut self.font_stretch, &patch.font_stretch);
        merge_option(&mut self.italic, &patch.italic);
        merge_option(&mut self.color, &patch.color);
        merge_option(&mut self.underline_stroke, &patch.underline_stroke);
        merge_option(&mut self.underline_gap, &patch.underline_gap);

        self.margin.merge(&patch.margin);
        self.padding.merge(&patch.padding);
    }
}

fn merge_option<T: Clone>(target: &mut Option<T>, patch: &Option<T>) {
    if patch.is_some() {
        *target = patch.clone();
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
    pub display: String,
    pub style: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct KeyStyle {
    pub prefix: Option<String>,
    pub label_style: Option<String>,
    pub bridge_tone: Option<bool>,
}

struct StyleAssignment<'a> {
    key: String,
    key_node: Node<'a>,
    value_node: Node<'a>,
}

pub fn parse_page_style(parser: &mut Parser, data: &AssignmentData) -> Option<PageStyle> {
    let node = data.value_node;

    if node.kind_id() != node_types::STYLE_ASSIGNMENTS {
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

        match ctx.assignment.key.as_str() {
            "width" => style.width = ctx.parse_number(),
            "height" => style.height = ctx.parse_number(),
            _ => ctx.apply_margin_modifier(&mut style.margin)?,
        }
    }

    Some(style)
}

pub fn parse_system_style(parser: &mut Parser, data: &AssignmentData) -> Option<SystemStyle> {
    let node = data.value_node;

    if node.kind_id() != node_types::STYLE_ASSIGNMENTS {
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
        let key = ctx.assignment.key.clone();

        match key.as_str() {
            "pulse-padding" => style.pulse_padding = ctx.parse::<f32>(),
            "marker-gap" => style.marker_gap = ctx.parse::<f32>(),
            "barline-stroke" => style.barline_stroke = ctx.parse_number(),
            "brace-stroke" => style.brace_stroke = ctx.parse_number(),
            "pickup" => {
                let value = ctx.parse::<String>()?;

                match value.as_str() {
                    "offset" => style.pickup = Some(Pickup::Offset),
                    "stretch" => style.pickup = Some(Pickup::Stretch),
                    _ => ctx.invalid_value("invalid pickup value"),
                }
            }
            _ => ctx.apply_box_modifier(&mut style.block.margin, &mut style.block.padding)?,
        }
    }

    Some(style)
}

pub fn parse_block_style(parser: &mut Parser, data: &AssignmentData) -> Option<BlockStyle> {
    let name = &data.key_name;
    let node = &data.value_node;

    if node.kind_id() != node_types::STYLE_ASSIGNMENTS {
        invalid_directive(parser, node.range(), name, "expected style assignments");
        return None;
    }

    let mut style = BlockStyle {
        margin: EdgeValues::unset(),
        padding: EdgeValues::unset(),
        center: None,
    };

    for assignment in node.named_children(&mut node.walk()) {
        if assignment.kind_id() != node_types::PARAMETER_ASSIGNMENT {
            continue;
        }

        let assignment = resolve_assignment(parser, assignment)?;
        let mut ctx = AssignmentContext::new(parser, &assignment, name, data.scope_id);
        let key = ctx.assignment.key.clone();

        if key == "center" {
            style.center = ctx.parse::<bool>();
        } else {
            ctx.apply_box_modifier(&mut style.margin, &mut style.padding)?;
        }
    }

    Some(style)
}

pub fn parse_style(parser: &mut Parser, data: &AssignmentData) -> Option<(String, ElementStyle)> {
    let node = data.value_node;

    if node.kind_id() != node_types::STYLE_ASSIGNMENTS {
        invalid_directive(parser, node.range(), "style", "expected style assignments");
        return None;
    }

    let mut style = ElementStyle {
        margin: EdgeValues::unset(),
        padding: EdgeValues::unset(),
        ..ElementStyle::default()
    };

    let mut name = None;

    for assignment in node.named_children(&mut node.walk()) {
        if assignment.kind_id() != node_types::PARAMETER_ASSIGNMENT {
            continue;
        }

        let assignment = resolve_assignment(parser, assignment)?;
        let mut ctx = AssignmentContext::new(parser, &assignment, "style", data.scope_id);
        let key = ctx.assignment.key.clone();

        match key.as_str() {
            "name" => name = ctx.parse(),
            "color" => style.color = ctx.parse(),
            "underline-stroke" => style.underline_stroke = ctx.parse_number(),
            "underline-gap" => style.underline_gap = ctx.parse_number(),
            "line-gap" => style.line_gap = ctx.parse_number(),
            "font-family" => style.font_family = ctx.parse(),
            "font-size" => style.font_size = ctx.parse_number(),

            "font-style" => {
                let value = ctx.parse::<String>()?;

                match value.as_str() {
                    "normal" => style.italic = Some(false),
                    "italic" => style.italic = Some(true),
                    _ => ctx.invalid_value("invalid font style"),
                }
            }
            "font-weight" => {
                let value = ctx.parse::<String>()?;

                if let Some(weight) = font_weight(&value) {
                    style.font_weight = Some(weight);
                } else {
                    ctx.invalid_value("invalid weight value");
                }
            }
            "font-stretch" => {
                let value = ctx.parse::<String>()?;

                if let Some(stretch) = FontStretch::parse(&value) {
                    style.font_stretch = Some(stretch);
                } else {
                    ctx.invalid_value("invalid stretch value");
                }
            }
            _ => ctx.apply_box_modifier(&mut style.margin, &mut style.padding)?,
        }
    }

    if let Some(name) = name {
        Some((name, style))
    } else {
        invalid_directive(parser, node.range(), "style", "missing 'name'");
        None
    }
}

pub fn parse_tempo(parser: &mut Parser, data: &AssignmentData) -> Option<TempoStyle> {
    let node = data.value_node;

    if node.kind_id() != node_types::STYLE_ASSIGNMENTS {
        invalid_directive(parser, node.range(), "tempo", "expected tempo style fields");
        return None;
    }

    let mut tempo = TempoStyle::default();
    let mut value = None;
    let mut display = None;

    for assignment in node.named_children(&mut node.walk()) {
        if assignment.kind_id() != node_types::PARAMETER_ASSIGNMENT {
            continue;
        }

        let assignment = resolve_assignment(parser, assignment)?;
        let mut ctx = AssignmentContext::new(parser, &assignment, "tempo", data.scope_id);
        let key = ctx.assignment.key.clone();

        match key.as_str() {
            "value" => value = ctx.parse_number(),
            "display" => display = ctx.parse(),
            "style" => tempo.style = ctx.parse(),
            _ => ctx.invalid_key(),
        }
    }

    if let Some(value) = value {
        if let Some(display) = display {
            tempo.value = value;
            tempo.display = display;

            return Some(tempo);
        } else {
            invalid_directive(parser, data.value_range, "tempo", "missing 'display' field");
        }
    } else {
        invalid_directive(parser, data.value_range, "tempo", "missing 'value' field");
    }

    None
}

pub fn parse_key(parser: &mut Parser, data: &AssignmentData) -> Option<KeyStyle> {
    let node = data.value_node;

    if node.kind_id() != node_types::STYLE_ASSIGNMENTS {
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
        let key = ctx.assignment.key.clone();

        match key.as_str() {
            "prefix" => key_style.prefix = ctx.parse(),
            "label-style" => key_style.label_style = ctx.parse(),
            "bridge-tone" => key_style.bridge_tone = ctx.parse(),
            _ => ctx.invalid_key(),
        }
    }

    Some(key_style)
}

fn resolve_assignment<'a>(parser: &mut Parser, node: Node<'a>) -> Option<StyleAssignment<'a>> {
    let key_node = node.child_by_field_name("name")?;
    let value_node = node.child_by_field_name("value")?;
    let key = parser.resolve_node_string(key_node)?;

    Some(StyleAssignment {
        key,
        key_node,
        value_node,
    })
}

fn invalid_directive(parser: &mut Parser, range: Range, name: &str, message: &str) {
    parser.reporter.error(
        range,
        DiagnosticKind::InvalidDirective(name.to_string(), message.to_string()),
    );
}

fn split_key(key: &str) -> (&str, Option<&str>) {
    match key.split_once('-') {
        Some((kind, side)) => (kind, Some(side)),
        None => (key, None),
    }
}

fn font_weight(weight: &str) -> Option<u16> {
    match weight {
        "thin" => Some(100),
        "extra-light" => Some(200),
        "light" => Some(300),
        "normal" => Some(400),
        "medium" => Some(500),
        "semibold" => Some(600),
        "bold" => Some(700),
        "extra-bold" => Some(800),
        "black" => Some(900),
        _ => None,
    }
}
