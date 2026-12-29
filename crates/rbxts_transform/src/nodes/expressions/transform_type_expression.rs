//! `nodes/expressions/transformTypeExpression.ts`

use rbxts_luau::Expr;
use tsrs_ast::{Kind, Node};
use tsrs_checker::SignatureKind;
use tsrs_core::P;

use crate::classes::prereqs::Prereqs;
use crate::classes::transform_state::TransformState;
use crate::nodes::expressions::transform_expression::transform_expression;
use crate::util::validate_lua_tuple::validate_tuple_signature;

/// `x as T`, `x!`, `x satisfies T`, `<T>x`, `x<T>`: the expression alone.
pub fn transform_type_expression(state: &mut TransformState<'_>, prereqs: &mut Prereqs, node: P<Node>) -> Expr {
    if node.kind() == Kind::ExpressionWithTypeArguments {
        let t = state.checker.get_type_at_location(node);
        for kind in [SignatureKind::Call, SignatureKind::Construct] {
            for &signature in state.checker.get_signatures_of_type_exported(t, kind) {
                validate_tuple_signature(state, node, signature);
            }
        }
    }
    let expression = node.expression().expect("a type expression wraps an expression");
    transform_expression(state, prereqs, expression)
}
