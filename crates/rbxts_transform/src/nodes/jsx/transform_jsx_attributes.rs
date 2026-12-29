//! `nodes/jsx/transformJsxAttributes.ts`

use rbxts_luau::{Expr, create};
use tsrs_ast::{Kind, Node};
use tsrs_core::P;

use crate::classes::prereqs::Prereqs;
use crate::classes::transform_state::TransformState;
use crate::nodes::expressions::transform_expression::transform_expression;
use crate::nodes::expressions::transform_object_literal_expression::transform_spread_assignment;
use crate::util::pointer::{MapPointer, assign_to_map_pointer, create_map_pointer, disable_map_inline};

/// `transformJsxAttribute`: `name={value}`, `name="value"` or a bare `name` (`true`).
fn transform_jsx_attribute(
    state: &mut TransformState<'_>,
    prereqs: &mut Prereqs,
    attribute: P<Node>,
    is_first: bool,
    attributes_ptr: &mut MapPointer,
) {
    let jsx_attribute = attribute.as_jsx_attribute();
    let mut initializer = jsx_attribute.initializer();
    if let Some(init) = initializer
        && init.kind() == Kind::JsxExpression
    {
        initializer = init.as_jsx_expression().expression();
    }

    let mut init_prereqs = Prereqs::new();
    let init = match initializer {
        Some(initializer) => transform_expression(state, &mut init_prereqs, initializer),
        None => create::bool(true),
    };

    if !init_prereqs.statements.is_empty() && !is_first {
        disable_map_inline(prereqs, attributes_ptr);
    }
    prereqs.push_list(init_prereqs.statements);

    // an identifier, or a namespaced name as `namespace:name`
    let name = create::string(jsx_attribute.name().text());
    assign_to_map_pointer(prereqs, attributes_ptr, name, init);
}

/// `transformJsxAttributes`: the props table, with the attributes and spread attributes in order.
pub fn transform_jsx_attributes(state: &mut TransformState<'_>, prereqs: &mut Prereqs, attributes: P<Node>) -> Expr {
    let mut attributes_ptr = create_map_pointer("attributes");
    for (i, &attribute) in attributes.properties().iter().enumerate() {
        if attribute.kind() == Kind::JsxAttribute {
            transform_jsx_attribute(state, prereqs, attribute, i == 0, &mut attributes_ptr);
        } else if let Some(inline) = transform_spread_assignment(state, prereqs, &mut attributes_ptr, attribute) {
            return inline;
        }
    }
    attributes_ptr.value
}
