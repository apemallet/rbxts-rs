//! `nodes/expressions/transformStringLiteral.ts`

use rbxts_luau::{Expr, Quote, create};
use tsrs_ast::{Kind, Node};
use tsrs_core::P;

use crate::classes::transform_state::TransformState;
use crate::shared::diagnostics::errors;
use crate::util::create_jsx_string::create_jsx_string;
use crate::util::create_string_from_literal::create_string_from_literal;
use crate::util::fixup_whitespace_and_decode_entities::decode_entities_in_text;
use crate::util::traversal::get_text;

fn quote_of(node: P<Node>) -> Quote {
    if get_text(node).starts_with('\'') { Quote::Single } else { Quote::Double }
}

/// A string literal that is no JSX attribute, keeping its quote character.
pub fn quoted_literal(node: P<Node>) -> Expr {
    create::string_quoted(create_string_from_literal(node), quote_of(node))
}

/// `transformStringLiteral`
pub fn transform_string_literal(state: &mut TransformState<'_>, node: P<Node>) -> Expr {
    // quoted JSX attributes decode entities but keep whitespace and backslashes literal
    if node.parent().is_some_and(|parent| parent.kind() == Kind::JsxAttribute) {
        return match decode_entities_in_text(node.text()) {
            Ok(text) => create_jsx_string(&text, quote_of(node)),
            Err(_) => {
                state.add_diagnostic(errors::no_invalid_jsx_entity(node));
                Expr::None
            }
        };
    }

    quoted_literal(node)
}
