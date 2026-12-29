use std::collections::BTreeMap;

use super::utils::{
    AssignmentContext, BoxAssignment, Choice, invalid_directive, resolve_assignment,
};
use crate::{
    ast::{
        parser::Parser,
        symbols::{ScopeId, SymbolId},
    },
    ts_utils::{node_types, types::AssignmentData},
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
    "voice-label",
    "octave-text",
    "superscript-text",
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

#[derive(Debug, Clone, Default, PartialEq)]
pub struct BoxStyle {
    pub margin: EdgeValues,
    pub border: EdgeValues,
    pub border_color: Option<String>,
    pub padding: EdgeValues,
}

impl BoxStyle {
    pub fn unset() -> Self {
        Self {
            margin: EdgeValues::unset(),
            border: EdgeValues::unset(),
            border_color: None,
            padding: EdgeValues::unset(),
        }
    }

    pub fn merge(&mut self, patch: &Self) {
        self.margin.merge(&patch.margin);
        self.border.merge(&patch.border);
        self.padding.merge(&patch.padding);

        merge_option(&mut self.border_color, &patch.border_color);
    }

    pub fn top(&self) -> f32 {
        self.margin.top + self.border.top + self.padding.top
    }

    pub fn right(&self) -> f32 {
        self.margin.right + self.border.right + self.padding.right
    }

    pub fn bottom(&self) -> f32 {
        self.margin.bottom + self.border.bottom + self.padding.bottom
    }

    pub fn left(&self) -> f32 {
        self.margin.left + self.border.left + self.padding.left
    }

    pub fn x_space(&self) -> f32 {
        self.left() + self.right()
    }

    pub fn y_space(&self) -> f32 {
        self.top() + self.bottom()
    }

    pub fn box_width(&self, container_width: f32) -> f32 {
        container_width - self.margin.left - self.margin.right
    }

    pub fn box_height(&self, content_height: f32) -> f32 {
        self.border.top
            + self.padding.top
            + content_height
            + self.padding.bottom
            + self.border.bottom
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

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum TextAlign {
    #[default]
    Left,
    Center,
    Right,
}

impl TextAlign {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Center => "center",
            Self::Right => "right",
        }
    }
}

impl Choice for TextAlign {
    const ERROR: &'static str = "invalid text alignment";

    fn parse_choice(value: &str) -> Option<Self> {
        match value {
            "left" => Some(Self::Left),
            "center" => Some(Self::Center),
            "right" => Some(Self::Right),
            _ => None,
        }
    }
}

#[derive(Debug, Default, Clone, PartialEq)]
pub struct ElementStyle {
    pub sid: ScopeId,
    pub name: String,
    pub font_family: Option<String>,
    pub font_size: Option<f32>,
    pub font_weight: Option<u16>,
    pub font_stretch: Option<FontStretch>,
    pub italic: Option<bool>,
    pub text_align: Option<TextAlign>,
    pub color: Option<String>,
    pub underline_stroke: Option<f32>,
    pub underline_gap: Option<f32>,
    pub box_style: BoxStyle,
    pub line_gap: Option<f32>,
    pub fields: BTreeMap<String, SymbolId>,
}

impl ElementStyle {
    pub fn merge(&mut self, patch: &Self) {
        merge_option(&mut self.font_family, &patch.font_family);
        merge_option(&mut self.font_size, &patch.font_size);
        merge_option(&mut self.font_weight, &patch.font_weight);
        merge_option(&mut self.font_stretch, &patch.font_stretch);
        merge_option(&mut self.italic, &patch.italic);
        merge_option(&mut self.text_align, &patch.text_align);
        merge_option(&mut self.color, &patch.color);
        merge_option(&mut self.underline_stroke, &patch.underline_stroke);
        merge_option(&mut self.underline_gap, &patch.underline_gap);
        merge_option(&mut self.line_gap, &patch.line_gap);

        self.box_style.merge(&patch.box_style);

        for (name, sid) in &patch.fields {
            self.fields.insert(name.clone(), *sid);
        }
    }

    pub fn gap_to(&self, next: &Self) -> f32 {
        self.box_style.right() + next.box_style.left()
    }
}

fn merge_option<T: Clone>(target: &mut Option<T>, patch: &Option<T>) {
    if let Some(value) = patch {
        *target = Some(value.clone());
    }
}

impl BoxAssignment for ElementStyle {
    fn box_style(&self) -> &BoxStyle {
        &self.box_style
    }

    fn box_parts_mut(&mut self) -> (&mut BTreeMap<String, SymbolId>, &mut BoxStyle) {
        (&mut self.fields, &mut self.box_style)
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct BlockStyle {
    pub sid: ScopeId,
    pub box_style: BoxStyle,
    pub center: Option<bool>,
    pub fields: BTreeMap<String, SymbolId>,
}

impl BlockStyle {
    pub fn merge(&mut self, patch: &Self) {
        self.box_style.merge(&patch.box_style);

        merge_option(&mut self.center, &patch.center);

        for (name, sid) in &patch.fields {
            self.fields.insert(name.clone(), *sid);
        }
    }
}

impl BoxAssignment for BlockStyle {
    fn box_style(&self) -> &BoxStyle {
        &self.box_style
    }

    fn box_parts_mut(&mut self) -> (&mut BTreeMap<String, SymbolId>, &mut BoxStyle) {
        (&mut self.fields, &mut self.box_style)
    }
}

pub fn parse_block_style(parser: &mut Parser, data: &AssignmentData) -> Option<BlockStyle> {
    let name = &data.key_name;
    let node = &data.value_node;

    if node.kind_id() != node_types::KV_ASSIGNMENTS {
        invalid_directive(parser, node.range(), name, "expected style assignments");
        return None;
    }

    let mut style = BlockStyle {
        sid: data.scope_id,
        box_style: BoxStyle::unset(),
        ..BlockStyle::default()
    };

    for assignment in node.named_children(&mut node.walk()) {
        if assignment.kind_id() != node_types::PARAMETER_ASSIGNMENT {
            continue;
        }

        let assignment = resolve_assignment(parser, assignment)?;
        let mut ctx = AssignmentContext::new(parser, &assignment, name, data.scope_id);

        match assignment.key.as_str() {
            "center" => ctx.assign(&mut style.fields, &mut style.center),
            _ => ctx.apply_box_modifier(&mut style),
        }
    }

    Some(style)
}

pub fn parse_style(parser: &mut Parser, data: &AssignmentData) -> Option<(String, ElementStyle)> {
    let node = data.value_node;

    if node.kind_id() != node_types::KV_ASSIGNMENTS {
        invalid_directive(parser, node.range(), "style", "expected style assignments");
        return None;
    }

    let mut style = ElementStyle {
        sid: data.scope_id,
        box_style: BoxStyle::unset(),
        ..ElementStyle::default()
    };

    for assignment in node.named_children(&mut node.walk()) {
        if assignment.kind_id() != node_types::PARAMETER_ASSIGNMENT {
            continue;
        }

        let assignment = resolve_assignment(parser, assignment)?;
        let fields = &mut style.fields;
        let mut ctx = AssignmentContext::new(parser, &assignment, "style", data.scope_id);

        match assignment.key.as_str() {
            "name" if let Some(value) = ctx.parse::<String>() => {
                ctx.record(fields, &value);
                style.name = value.value;
            }
            "color" => ctx.assign(fields, &mut style.color),
            "underline-stroke" => ctx.assign_number(fields, &mut style.underline_stroke),
            "underline-gap" => ctx.assign_number(fields, &mut style.underline_gap),
            "line-gap" => ctx.assign_number(fields, &mut style.line_gap),
            "font-family" => ctx.assign(fields, &mut style.font_family),
            "font-size" => ctx.assign_number(fields, &mut style.font_size),
            "text-align" => ctx.assign_choice(fields, &mut style.text_align),

            "font-style" if let Some(symbol) = ctx.parse::<String>() => {
                match symbol.value.as_str() {
                    "normal" => {
                        ctx.record(fields, &symbol);
                        style.italic = Some(false);
                    }
                    "italic" => {
                        ctx.record(fields, &symbol);
                        style.italic = Some(true);
                    }
                    _ => ctx.invalid_value("invalid font style"),
                }
            }

            "font-weight" if let Some(value) = ctx.parse::<String>() => {
                if let Some(weight) = font_weight(value.value.as_str()) {
                    ctx.record(fields, &value);
                    style.font_weight = Some(weight);
                } else {
                    ctx.invalid_value("invalid weight value");
                }
            }

            "font-stretch" if let Some(value) = ctx.parse::<String>() => {
                if let Some(stretch) = FontStretch::parse(value.value.as_str()) {
                    ctx.record(fields, &value);
                    style.font_stretch = Some(stretch);
                } else {
                    ctx.invalid_value("invalid stretch value");
                }
            }
            _ => ctx.apply_box_modifier(&mut style),
        }
    }

    if !style.fields.contains_key("name") {
        invalid_directive(parser, node.range(), "style", "missing 'name'");
        return None;
    }

    Some((style.name.clone(), style))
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
