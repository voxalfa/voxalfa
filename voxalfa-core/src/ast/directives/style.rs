use super::utils::{AssignmentContext, invalid_directive, resolve_assignment};
use crate::{
    ast::parser::Parser,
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

pub fn parse_block_style(parser: &mut Parser, data: &AssignmentData) -> Option<BlockStyle> {
    let name = &data.key_name;
    let node = &data.value_node;

    if node.kind_id() != node_types::KV_ASSIGNMENTS {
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
        let key = assignment.key.clone();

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

    if node.kind_id() != node_types::KV_ASSIGNMENTS {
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
        let key = assignment.key.clone();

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
