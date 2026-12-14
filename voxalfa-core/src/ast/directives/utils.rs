use tree_sitter::Node;

use crate::{
    ast::{parser::Parser, symbols::ScopeId},
    diagnostics::types::DiagnosticKind,
    ts_utils::{parsing::ParseNode, range::Range},
};

use super::style::EdgeValues;

pub struct AssignmentContext<'a, 'b, 'c> {
    parser: &'a mut Parser<'b>,
    assignment: &'a Assignment<'c>,
    name: &'a str,
    scope_id: ScopeId,
}

impl<'a, 'b, 'c> AssignmentContext<'a, 'b, 'c> {
    pub fn new(
        parser: &'a mut Parser<'b>,
        assignment: &'a Assignment<'c>,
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

    pub fn parse<T: ParseNode>(&mut self) -> Option<T> {
        self.parser
            .parse_node(self.assignment.value_node, self.scope_id)
    }

    pub fn parse_number(&mut self) -> Option<f32> {
        let value = self.parse::<f32>()?;

        if value == 0.0 {
            self.invalid_value("value must be non-zero");
            return None;
        }

        Some(value)
    }

    pub fn invalid_key(&mut self) {
        let message = self.assignment.key.clone();

        invalid_directive(
            self.parser,
            self.assignment.key_node.range(),
            self.name,
            &message,
        );
    }

    pub fn invalid_value(&mut self, message: &str) {
        invalid_directive(
            self.parser,
            self.assignment.value_node.range(),
            self.name,
            message,
        );
    }

    pub fn apply_box_modifier(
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

    pub fn apply_margin_modifier(&mut self, margin: &mut EdgeValues) -> Option<()> {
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

pub struct Assignment<'a> {
    pub key: String,
    pub key_node: Node<'a>,
    pub value_node: Node<'a>,
}

pub fn resolve_assignment<'a>(parser: &mut Parser, node: Node<'a>) -> Option<Assignment<'a>> {
    let key_node = node.child_by_field_name("name")?;
    let value_node = node.child_by_field_name("value")?;
    let key = parser.resolve_node_string(key_node)?;

    Some(Assignment {
        key,
        key_node,
        value_node,
    })
}

pub fn invalid_directive(parser: &mut Parser, range: Range, name: &str, message: &str) {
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
