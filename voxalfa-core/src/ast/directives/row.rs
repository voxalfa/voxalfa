use std::collections::BTreeMap;

use crate::{
    ast::{
        parser::Parser,
        symbols::{ScopeId, SymbolId, SymbolRef},
    },
    diagnostics::types::DiagnosticKind,
    ts_utils::{node_types, types::AssignmentData},
};

use super::{
    template::Template,
    utils::{AssignmentContext, invalid_directive, resolve_assignment},
};

#[derive(Debug, Clone, Default)]
pub struct RowCell {
    pub templates: Vec<Template>,
    pub styles: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct Row {
    pub sid: ScopeId,
    pub left: Option<RowCell>,
    pub center: Option<RowCell>,
    pub right: Option<RowCell>,
    pub style: Option<String>,
    pub fields: BTreeMap<String, SymbolId>,
}

impl Row {
    pub fn is_empty(&self) -> bool {
        self.left.is_none() && self.center.is_none() && self.right.is_none()
    }
}

pub fn parse_row(context: &mut Parser, data: &AssignmentData, directive: &str) -> Option<Row> {
    let node = data.value_node;
    let scope_id = data.scope_id;

    if node.kind_id() != node_types::KV_ASSIGNMENTS {
        context.reporter.error(
            node.range(),
            DiagnosticKind::InvalidDirective(
                directive.to_string(),
                "expected assignments".to_string(),
            ),
        );

        return None;
    }

    let mut raw = RawRow::default();
    let mut fields = BTreeMap::new();
    let mut cursor = node.walk();

    for assignment_node in node.named_children(&mut cursor) {
        match assignment_node.kind_id() {
            node_types::PARAMETER_ASSIGNMENT => {}
            _ => continue,
        }

        let assignment = resolve_assignment(context, assignment_node)?;
        let key = assignment.key.as_str();
        let key_range = assignment.key_node.range();
        let mut ctx = AssignmentContext::new(context, &assignment, directive, scope_id);

        if key == "style" {
            ctx.assign(&mut fields, &mut raw.style);
            continue;
        }

        let (name, is_style) = match key.strip_suffix("-style") {
            Some(name) => (name, true),
            None => (key, false),
        };

        let cell = match name {
            "left" => &mut raw.left,
            "center" => &mut raw.center,
            "right" => &mut raw.right,
            _ => {
                invalid_directive(
                    context,
                    key_range,
                    directive,
                    &format!("unknown cell '{key}'"),
                );
                continue;
            }
        };

        if let Some(value) = ctx.parse::<Vec<_>>() {
            ctx.record(&mut fields, &value);

            if is_style {
                cell.styles = value.value.into_iter().map(|v| v.value).collect();
            } else {
                cell.templates = parse_templates(context, value.value, directive);
            }
        }
    }

    let row = Row {
        sid: scope_id,
        left: raw.left.into_cell(),
        center: raw.center.into_cell(),
        right: raw.right.into_cell(),
        style: raw.style,
        fields,
    };

    if row.is_empty() {
        context.reporter.error(
            node.range(),
            DiagnosticKind::InvalidDirective(
                directive.to_string(),
                "expected at least one of left, center, or right".to_string(),
            ),
        );

        return None;
    }

    Some(row)
}

fn parse_templates(
    context: &mut Parser,
    values: Vec<SymbolRef<String>>,
    directive: &str,
) -> Vec<Template> {
    values
        .into_iter()
        .filter_map(|v| {
            let range = context.tree.get_symbol_range(v.sid);

            Template::parse(&v.value)
                .inspect_err(|error| {
                    context.reporter.error(
                        range,
                        DiagnosticKind::InvalidDirective(directive.to_string(), error.to_string()),
                    );
                })
                .ok()
        })
        .collect()
}

#[derive(Default)]
struct RawRow {
    left: RawCell,
    center: RawCell,
    right: RawCell,
    style: Option<String>,
}

#[derive(Default)]
struct RawCell {
    templates: Vec<Template>,
    styles: Vec<String>,
}

impl RawCell {
    fn into_cell(self) -> Option<RowCell> {
        if self.templates.is_empty() {
            return None;
        }

        Some(RowCell {
            templates: self.templates,
            styles: self.styles,
        })
    }
}
