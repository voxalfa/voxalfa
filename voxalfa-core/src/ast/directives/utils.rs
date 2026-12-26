use std::collections::BTreeMap;

use tree_sitter::Node;

use crate::{
    ast::{
        parser::Parser,
        symbols::{ScopeId, ScopeKind, SymbolId, SymbolKind, SymbolRef},
    },
    diagnostics::types::DiagnosticKind,
    ts_utils::{parsing::ParseNode, range::Range},
};

use super::style::{BoxStyle, EdgeValues};

pub trait BoxAssignment {
    fn box_style(&self) -> &BoxStyle;
    fn box_parts_mut(&mut self) -> (&mut BTreeMap<String, SymbolId>, &mut BoxStyle);

    fn top(&self) -> f32 {
        self.box_style().top()
    }

    fn right(&self) -> f32 {
        self.box_style().right()
    }

    fn bottom(&self) -> f32 {
        self.box_style().bottom()
    }

    fn left(&self) -> f32 {
        self.box_style().left()
    }

    fn x_space(&self) -> f32 {
        self.box_style().x_space()
    }

    fn y_space(&self) -> f32 {
        self.box_style().y_space()
    }
}

pub trait Choice: Copy {
    const ERROR: &'static str;

    fn parse_choice(value: &str) -> Option<Self>;
}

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
        parent_scope: ScopeId,
    ) -> Self {
        let scope_id =
            parser
                .tree
                .add_scope(ScopeKind::Assignment, assignment.range, Some(parent_scope));

        Self {
            parser,
            assignment,
            name,
            scope_id,
        }
    }

    pub fn parse<T: ParseNode>(&mut self) -> Option<SymbolRef<T>> {
        let key_sid = self.parser.tree.add_symbol(
            SymbolKind::Key(self.assignment.key.clone()),
            self.assignment.key_node.range(),
            self.scope_id,
        );

        self.parser
            .tree
            .store_key_ref(self.assignment.key.clone(), key_sid);

        let value = self
            .parser
            .parse_node(self.assignment.value_node, self.scope_id)?;

        let value_sid = self.parser.tree.add_symbol(
            T::symbol_kind(),
            self.assignment.value_node.range(),
            self.scope_id,
        );

        Some(SymbolRef::new(value_sid, value))
    }

    pub fn parse_number(&mut self) -> Option<SymbolRef<f32>> {
        let value = self.parse::<f32>()?;

        if value.value == 0.0 {
            self.invalid_value("value must be non-zero");
            return None;
        }

        Some(value)
    }

    pub fn record<T>(&mut self, fields: &mut BTreeMap<String, SymbolId>, symbol: &SymbolRef<T>) {
        fields.insert(self.assignment.key.clone(), symbol.sid);
    }

    pub fn assign<T: ParseNode>(
        &mut self,
        fields: &mut BTreeMap<String, SymbolId>,
        target: &mut Option<T>,
    ) {
        if let Some(symbol) = self.parse::<T>() {
            self.record(fields, &symbol);
            *target = Some(symbol.value);
        }
    }

    pub fn assign_number(
        &mut self,
        fields: &mut BTreeMap<String, SymbolId>,
        target: &mut Option<f32>,
    ) {
        if let Some(symbol) = self.parse_number() {
            self.record(fields, &symbol);
            *target = Some(symbol.value);
        }
    }

    pub fn assign_choice<T: Choice>(
        &mut self,
        fields: &mut BTreeMap<String, SymbolId>,
        target: &mut Option<T>,
    ) {
        let Some(value) = self.parse::<String>() else {
            return;
        };

        let Some(parsed) = T::parse_choice(value.value.as_str()) else {
            self.invalid_value(T::ERROR);
            return;
        };

        self.record(fields, &value);
        *target = Some(parsed);
    }

    pub fn invalid_key(&mut self) {
        invalid_directive(
            self.parser,
            self.assignment.key_node.range(),
            self.name,
            &format!("unknown field ({})", self.assignment.key),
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

    pub fn apply_box_modifier<T: BoxAssignment>(&mut self, target: &mut T) {
        let (fields, style) = target.box_parts_mut();

        if self.assignment.key == "border-color" {
            self.assign(fields, &mut style.border_color);
            return;
        }

        let Some(value) = self.parse() else { return };
        let (kind, side) = split_key(&self.assignment.key);

        let edges = match kind {
            "margin" => &mut style.margin,
            "border" => &mut style.border,
            "padding" => &mut style.padding,
            _ => {
                self.invalid_key();
                return;
            }
        };

        self.apply_edges(fields, kind, side, edges, value);
    }

    pub fn apply_margin_modifier(
        &mut self,
        fields: &mut BTreeMap<String, SymbolId>,
        margin: &mut EdgeValues,
    ) {
        let Some(value) = self.parse() else { return };
        let (kind, side) = split_key(&self.assignment.key);

        if kind == "margin" {
            self.apply_edges(fields, kind, side, margin, value);
        } else {
            self.invalid_key();
        }
    }

    fn apply_edges(
        &mut self,
        fields: &mut BTreeMap<String, SymbolId>,
        kind: &str,
        side: Option<&str>,
        edges: &mut EdgeValues,
        value: SymbolRef<f32>,
    ) {
        let mut set = |field: &mut f32, suffix: &str| {
            *field = value.value;
            fields.insert(format!("{kind}-{suffix}"), value.sid);
        };

        match side {
            None => {
                set(&mut edges.top, "top");
                set(&mut edges.right, "right");
                set(&mut edges.bottom, "bottom");
                set(&mut edges.left, "left");
            }
            Some("top") => set(&mut edges.top, "top"),
            Some("right") => set(&mut edges.right, "right"),
            Some("bottom") => set(&mut edges.bottom, "bottom"),
            Some("left") => set(&mut edges.left, "left"),
            Some("x") => {
                set(&mut edges.left, "left");
                set(&mut edges.right, "right");
            }
            Some("y") => {
                set(&mut edges.top, "top");
                set(&mut edges.bottom, "bottom");
            }
            _ => self.invalid_key(),
        }
    }
}

pub struct Assignment<'a> {
    pub key: String,
    pub key_node: Node<'a>,
    pub value_node: Node<'a>,
    pub range: Range,
}

pub fn resolve_assignment<'a>(parser: &mut Parser, node: Node<'a>) -> Option<Assignment<'a>> {
    let key_node = node.child_by_field_name("name")?;
    let value_node = node.child_by_field_name("value")?;
    let key = parser.resolve_node_string(key_node)?;

    Some(Assignment {
        key,
        key_node,
        value_node,
        range: node.range(),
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
