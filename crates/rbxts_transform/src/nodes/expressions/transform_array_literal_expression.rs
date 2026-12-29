//! `nodes/expressions/transformArrayLiteralExpression.ts`

use rbxts_luau::{AssignmentOperator, BinaryOperator, Expr, UnaryOperator, create, globals};
use tsrs_ast::{Kind, Node};
use tsrs_core::P;

use crate::classes::prereqs::{Prereqs, temp_id};
use crate::classes::transform_state::TransformState;
use crate::nodes::expressions::transform_expression::transform_expression;
use crate::util::create_spread_loop::{add_array, create_spread_loop};
use crate::util::ensure_transform_order::ensure_transform_order;
use crate::util::pointer::{ArrayPointer, create_array_pointer, disable_array_inline};
use crate::util::types::{is_array_type, is_definitely_type};

/// `transformArrayLiteralExpression`: an inline array, or, from the first spread (or element with prerequisites) on,
/// a temporary filled with `table.move`, loops and indexed assignments.
///
/// rbxts-rs: an array that starts with the values of another is a clone of that one. `table.clone` makes it at its full
/// size, where roblox-ts moves the values into an empty table: 25 to 70 % less time in Studio.
pub fn transform_array_literal_expression(
    state: &mut TransformState<'_>,
    prereqs: &mut Prereqs,
    node: P<Node>,
) -> Expr {
    let elements = node.elements();
    if !elements.iter().any(|element| element.kind() == Kind::SpreadElement) {
        return create::array(ensure_transform_order(state, prereqs, elements));
    }

    let mut ptr = create_array_pointer("array");
    let length_id = temp_id("length");
    let length = Expr::TemporaryIdentifier(length_id.clone());
    // the elements after those `length` counts
    let mut pending_elements: u32 = 0;

    // the array pointer becomes an identifier once, when inline construction ends
    let end_inline = |prereqs: &mut Prereqs, ptr: &mut ArrayPointer| {
        disable_array_inline(prereqs, ptr);
        prereqs.push(create::local(length_id.clone(), Some(create::unary(UnaryOperator::Len, ptr.value.clone()))));
    };

    for (i, &element) in elements.iter().enumerate() {
        if element.kind() == Kind::SpreadElement {
            let expression = element.expression().expect("a spread element has an expression");
            let t = state.get_type(expression);
            let is_array = is_definitely_type(state, t, &[&is_array_type]);
            if i == 0 && is_array {
                let copy = match transform_expression(state, prereqs, expression) {
                    // `{ pair() }` of a LuaTuple, or an array written there: nothing else has it
                    new @ Expr::Array(_) => new,
                    list => create::call(globals::table::clone(), vec![list]),
                };
                if elements.len() == 1 {
                    return copy;
                }
                ptr.value = prereqs.push_to_var(copy, &ptr.name);
                prereqs
                    .push(create::local(length_id.clone(), Some(create::unary(UnaryOperator::Len, ptr.value.clone()))));
                continue;
            }
            if matches!(ptr.value, Expr::Array(_)) {
                end_inline(prereqs, &mut ptr);
            }

            let spread_exp = transform_expression(state, prereqs, expression);
            if is_array {
                // table.move includes the pending offset in its destination without consuming it
                let should_update_length_id = i < elements.len() - 1;
                add_array(prereqs, spread_exp, &ptr.value, &length, pending_elements, should_update_length_id);
            } else {
                let spread_loop = create_spread_loop(state, prereqs, expression, spread_exp, &ptr.value, &length);

                // fold pending elements into the length once, even for an empty iterable
                if pending_elements > 0 {
                    prereqs.push(create::assignment(
                        length.clone(),
                        AssignmentOperator::Add,
                        create::number(f64::from(pending_elements)),
                    ));
                    pending_elements = 0;
                }
                prereqs.push_list(spread_loop);
            }
        } else {
            let mut expression_prereqs = Prereqs::new();
            let expression = transform_expression(state, &mut expression_prereqs, element);
            if matches!(ptr.value, Expr::Array(_)) && !expression_prereqs.statements.is_empty() {
                end_inline(prereqs, &mut ptr);
            }
            if let Expr::Array(members) = &mut ptr.value {
                members.push(expression);
            } else {
                prereqs.push_list(expression_prereqs.statements);
                let index = create::binary(
                    length.clone(),
                    BinaryOperator::Add,
                    create::number(f64::from(pending_elements + 1)),
                );
                prereqs.push(create::assignment(
                    create::computed_index(ptr.value.clone(), index),
                    AssignmentOperator::Assign,
                    expression,
                ));
                pending_elements += 1;
            }
        }
    }

    ptr.value
}
