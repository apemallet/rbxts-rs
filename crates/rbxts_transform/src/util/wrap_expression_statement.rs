//! `util/wrapExpressionStatement.ts`

use rbxts_luau::{Expr, Stmt, create};

use crate::classes::prereqs::temp_id;
use crate::util::wrap_return_if_lua_tuple::get_tuple_call;

/// An expression evaluated for its effects: a call statement, nothing for a temporary or `None`, else
/// `local _ = expression`.
pub fn wrap_expression_statement(node: Expr) -> Vec<Stmt> {
    match get_tuple_call(node).unwrap_or_else(|value| value) {
        Expr::TemporaryIdentifier(_) | Expr::None => Vec::new(),
        node @ (Expr::Call(_) | Expr::MethodCall(_)) => vec![create::call_statement(node)],
        node => vec![create::local(temp_id(""), Some(node))],
    }
}
