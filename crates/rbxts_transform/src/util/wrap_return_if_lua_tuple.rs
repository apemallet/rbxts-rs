//! `util/wrapReturnIfLuaTuple.ts`: calls that return several values, as `LuaTuple`.

use rbxts_luau::{Expr, create};
use tsrs_ast::Node;
use tsrs_checker::{SignatureKind, Type, TypeFlags};
use tsrs_core::P;

use crate::classes::transform_state::TransformState;
use crate::util::symbols::is_used_as_statement;
use crate::util::types::is_lua_tuple_type;

fn is_mixed_tuple_union(state: &mut TransformState<'_>, t: P<Type>) -> bool {
    t.flags().intersects(TypeFlags::Union) && t.types().iter().any(|&part| is_lua_tuple_type(state, part))
}

/// The type the call's own signature returns.
fn get_call_return_type(state: &mut TransformState<'_>, node: P<Node>) -> P<Type> {
    let signature = state.checker.get_resolved_signature_exported(node);
    let return_type = state.checker.get_return_type_of_signature_exported(signature);
    let return_type = state.checker.get_non_optional_type(return_type);

    // an optional receiver can skip the call without changing the callee's return convention
    if tsrs_ast::is_optional_chain(node) && is_mixed_tuple_union(state, return_type) {
        let callee_type = state.get_type(node.expression().expect("a call has a callee"));
        let callee_type = state.checker.get_non_nullable_type(callee_type);
        for &target in state.checker.get_signatures_of_type_exported(callee_type, SignatureKind::Call) {
            if target.declaration() == signature.declaration() {
                let target_type = state.checker.get_return_type_of_signature_exported(target);
                if is_lua_tuple_type(state, target_type) {
                    return target_type;
                }
                break;
            }
        }
    }
    return_type
}

/// `wrapReturnIfLuaTuple`: a call that returns a `LuaTuple` becomes `{ call }`. What reads it (a destructuring, a
/// `return`, a statement) takes the call back out with [`get_tuple_call`], so no table is made there.
pub fn wrap_return_if_lua_tuple(state: &mut TransformState<'_>, node: P<Node>, exp: Expr) -> Expr {
    if exp.is_call() {
        let return_type = get_call_return_type(state, node);
        if is_lua_tuple_type(state, return_type) {
            return create::array(vec![exp]);
        }
    }
    exp
}

/// [`wrap_return_if_lua_tuple`] for what a macro expanded to.
pub fn wrap_macro_return_if_lua_tuple(state: &mut TransformState<'_>, node: P<Node>, exp: Expr) -> Expr {
    if exp.is_call() {
        let return_type = get_call_return_type(state, node);
        if is_lua_tuple_type(state, return_type) {
            return create::array(vec![exp]);
        }
        // a missing `table.remove` result must still supply a single nil
        if is_mixed_tuple_union(state, return_type) && !is_used_as_statement(node) {
            return create::paren(exp);
        }
    }
    exp
}

/// The value is `{ call }`.
pub fn is_tuple_call(value: &Expr) -> bool {
    matches!(value, Expr::Array(members) if matches!(members.as_slice(), [member] if member.is_call()))
}

/// `getTupleCall`: the call in `{ call }`, or the value as it was.
pub fn get_tuple_call(value: Expr) -> Result<Expr, Expr> {
    match value {
        Expr::Array(mut members) if members.len() == 1 && members[0].is_call() => {
            Ok(members.pop().expect("one member"))
        }
        value => Err(value),
    }
}
