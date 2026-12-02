use tree_sitter::{Node, Range};

use crate::{
    ast::{parser::Parser, symbols::ScopeId},
    diagnostics::types::DiagnosticKind,
    ts_utils::{node_types, types::AssignmentData},
};

use super::template::Template;

#[derive(Debug, Clone, Default)]
pub struct RowCell {
    pub templates: Vec<Template>,
    pub styles: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct Row {
    pub left: Option<RowCell>,
    pub center: Option<RowCell>,
    pub right: Option<RowCell>,
    pub style: Option<String>,
}

impl Row {
    pub fn is_empty(&self) -> bool {
        self.left.is_none() && self.center.is_none() && self.right.is_none()
    }
}

pub fn parse_row(context: &mut Parser, data: &AssignmentData, directive: &str) -> Option<Row> {
    let node = data.value_node;
    let scope_id = data.scope_id;

    if node.kind_id() != node_types::STYLE_ASSIGNMENTS {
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
    let mut cursor = node.walk();

    for assignment in node.named_children(&mut cursor) {
        let Some((key, key_range, value_node)) = assignment_parts(context, assignment) else {
            continue;
        };

        if key == "style" {
            raw.style = context.parse_node::<String>(value_node, scope_id);
            continue;
        }

        let (name, styles) = match key.strip_suffix("-style") {
            Some(name) => (name, true),
            None => (key.as_str(), false),
        };

        let Some(cell) = raw.cell_mut(name) else {
            context.reporter.error(
                key_range,
                DiagnosticKind::InvalidDirective(
                    directive.to_string(),
                    format!("unknown cell '{key}'"),
                ),
            );
            continue;
        };

        if styles {
            cell.styles = parse_styles(context, value_node, scope_id);
        } else {
            cell.templates = parse_templates(context, value_node, scope_id, directive);
        }
    }

    let row = Row {
        left: raw.left.into_cell(),
        center: raw.center.into_cell(),
        right: raw.right.into_cell(),
        style: raw.style,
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

fn assignment_parts<'a>(context: &mut Parser, node: Node<'a>) -> Option<(String, Range, Node<'a>)> {
    if node.kind_id() != node_types::PARAMETER_ASSIGNMENT {
        return None;
    }

    let key_node = node.child_by_field_name("name")?;
    let value_node = node.child_by_field_name("value")?;
    let key = context.resolve_node_string(key_node)?;

    Some((key, key_node.range(), value_node))
}

fn parse_templates(
    context: &mut Parser,
    node: Node<'_>,
    scope_id: ScopeId,
    directive: &str,
) -> Vec<Template> {
    let Some(values) =
        context.parse_node::<Vec<crate::ast::symbols::SymbolRef<String>>>(node, scope_id)
    else {
        return Vec::new();
    };

    values
        .into_iter()
        .filter_map(|value| {
            let range = context.tree.get_symbol_range(value.sid);

            Template::parse(&value.value)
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

fn parse_styles(context: &mut Parser, node: Node<'_>, scope_id: ScopeId) -> Vec<String> {
    context
        .parse_node::<Vec<crate::ast::symbols::SymbolRef<String>>>(node, scope_id)
        .unwrap_or_default()
        .into_iter()
        .map(|value| value.value)
        .collect()
}

#[derive(Default)]
struct RawRow {
    left: RawCell,
    center: RawCell,
    right: RawCell,
    style: Option<String>,
}

impl RawRow {
    fn cell_mut(&mut self, name: &str) -> Option<&mut RawCell> {
        match name {
            "left" => Some(&mut self.left),
            "center" => Some(&mut self.center),
            "right" => Some(&mut self.right),
            _ => None,
        }
    }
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
