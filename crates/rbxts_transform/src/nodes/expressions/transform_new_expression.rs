//! `nodes/expressions/transformNewExpression.ts`

use rbxts_luau::{Expr, create};
use tsrs_ast::Node;
use tsrs_core::P;

use crate::classes::prereqs::Prereqs;
use crate::classes::transform_state::TransformState;
use crate::util::convert_to_indexable_expression::convert_to_indexable_expression;
use crate::util::ensure_transform_order::ensure_transform_order;
use crate::util::evaluation::builtins::try_mark_pure_constructor;
use crate::util::types::get_first_construct_symbol;
use crate::util::validate_not_any::validate_not_any_type;
use crate::util::wrap_return_if_lua_tuple::wrap_return_if_lua_tuple;

/// `transformNewExpression`: a constructor macro (`new Map()`), or `Class.new(args)`.
pub fn transform_new_expression(state: &mut TransformState<'_>, prereqs: &mut Prereqs, node: P<Node>) -> Expr {
    // rbxts-rs: plugins are asked before constructor macros (docs/design.md, "Plugins")
    if let Some(claimed) = crate::plugins::dispatch::claim_new(state, prereqs, node) {
        return claimed;
    }
    let class_expression = node.expression().expect("a new expression has an expression");
    validate_not_any_type(state, class_expression);

    if let Some(symbol) = get_first_construct_symbol(state, class_expression)
        && let Some(r#macro) = state.macro_manager.get_constructor_macro(symbol)
    {
        return (r#macro.transform)(state, prereqs, node);
    }

    let mut nodes = vec![class_expression];
    nodes.extend(node.arguments());
    let mut args = ensure_transform_order(state, prereqs, &nodes);
    let class = convert_to_indexable_expression(args.remove(0));
    let mut call = create::call(create::property(class, "new"), args);
    // rbxts-rs: `new UDim2(…)` and the like, for the JSX ordering (`try_mark_pure_constructor`)
    try_mark_pure_constructor(state, node, class_expression, None, node.arguments(), &mut call);
    wrap_return_if_lua_tuple(state, node, call)
}
