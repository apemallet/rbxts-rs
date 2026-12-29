//! `util/breakIf.ts`

use rbxts_luau::{ElseBody, Expr, Stmt, create};

/// `if condition then break end`
pub fn break_if(condition: Expr) -> Stmt {
    create::if_stmt(condition, vec![create::break_stmt()], ElseBody::default())
}
