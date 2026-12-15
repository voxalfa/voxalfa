use std::collections::BTreeMap;

use crate::{
    ast::{
        parser::Parser,
        symbols::{FieldAssign, ScopeId, SymbolId},
    },
    diagnostics::types::DiagnosticKind,
    ts_utils::{node_types, types::AssignmentData},
};

use super::utils::{AssignmentContext, invalid_directive, resolve_assignment};

#[derive(Debug, Default)]
pub struct SectionDirective {
    pub labels: Vec<Label>,
}

impl FieldAssign for SectionDirective {
    fn assign_field(&mut self, data: AssignmentData, context: &mut Parser) {
        match data.key_name.as_str() {
            "label" => self.labels.extend(parse_label(context, &data)),
            _ => {
                context.reporter.error(
                    data.key_range,
                    DiagnosticKind::UnknownDirective(data.key_name),
                );
            }
        }
    }
}

#[derive(Debug, Clone)]
pub struct Label {
    pub sid: ScopeId,
    pub text: String,
    pub style: Option<String>,
    pub index: f32,
    pub align: LabelAlign,
    pub fields: BTreeMap<String, SymbolId>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum LabelAlign {
    #[default]
    Start,
    Center,
    End,
}

impl LabelAlign {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Center => "center",
            Self::End => "end",
        }
    }
}

impl TryFrom<&str> for LabelAlign {
    type Error = ();

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "start" => Ok(Self::Start),
            "center" => Ok(Self::Center),
            "end" => Ok(Self::End),
            _ => Err(()),
        }
    }
}

pub fn parse_label(parser: &mut Parser, data: &AssignmentData) -> Option<Label> {
    let node = data.value_node;

    if node.kind_id() != node_types::KV_ASSIGNMENTS {
        invalid_directive(parser, node.range(), "label", "expected label fields");
        return None;
    }

    let mut text = None;
    let mut style = None;
    let mut index = None;
    let mut align = LabelAlign::default();
    let mut fields = BTreeMap::new();

    for assignment in node.named_children(&mut node.walk()) {
        if assignment.kind_id() != node_types::PARAMETER_ASSIGNMENT {
            continue;
        }

        let assignment = resolve_assignment(parser, assignment)?;
        let mut ctx = AssignmentContext::new(parser, &assignment, "label", data.scope_id);

        match assignment.key.as_str() {
            "text" => ctx.assign(&mut fields, &mut text),
            "style" => ctx.assign(&mut fields, &mut style),
            "index" => ctx.assign::<f32>(&mut fields, &mut index),

            "align" if let Some(symbol) = ctx.parse::<String>() => {
                match LabelAlign::try_from(symbol.value.as_str()) {
                    Ok(value_align) => {
                        ctx.record(&mut fields, &symbol);
                        align = value_align;
                    }
                    Err(()) => ctx.invalid_value("invalid align value"),
                }
            }
            _ => ctx.invalid_key(),
        }
    }

    let Some(text) = text else {
        invalid_directive(parser, data.full_range, "label", "missing 'text' field");
        return None;
    };

    Some(Label {
        sid: data.scope_id,
        index: index.unwrap_or_default(),
        text,
        style,
        align,
        fields,
    })
}
