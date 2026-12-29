//! `util/addIndexDiagnostics.ts`

use tsrs_ast::{Kind, Node};
use tsrs_checker::{SignatureKind, Type};
use tsrs_core::P;

use crate::classes::transform_state::TransformState;
use crate::shared::diagnostics::errors;
use crate::util::is_method::is_method;
use crate::util::is_valid_method_index_without_call::is_valid_method_index_without_call;
use crate::util::traversal::skip_upwards;
use crate::util::types::{get_first_defined_symbol, is_lua_tuple_type, is_possibly_type, string_literal_value};
use crate::util::validate_lua_tuple::{get_member_type, has_single_value_declaration};

fn is_length_literal(_: &mut TransformState<'_>, t: P<Type>) -> bool {
    string_literal_value(t) == Some("length")
}

fn is_tuple(_: &mut TransformState<'_>, t: P<Type>) -> bool {
    t.is_tuple_type()
}

fn is_length_property_name(state: &mut TransformState<'_>, node: P<Node>) -> bool {
    if node.kind() == Kind::ComputedPropertyName {
        let argument_type = state.get_type(node.expression().expect("a computed name has an expression"));
        return is_possibly_type(state, argument_type, &[&is_length_literal]);
    }
    matches!(node.kind(), Kind::Identifier | Kind::StringLiteral) && node.text() == "length"
}

/// The member is a function that was declared to return one value, and returns a `LuaTuple` in this instantiation.
fn hides_single_value(
    state: &mut TransformState<'_>,
    node: P<Node>,
    member_type: P<Type>,
    receiver_type: P<Type>,
) -> bool {
    // extracting a callback can erase its original return type from the emitted declaration
    let t = match node.parent().filter(|p| p.kind() == Kind::BindingElement) {
        Some(element) => match get_member_type(state, receiver_type, node) {
            Some(t) => t,
            None => state.get_type(element.name().expect("a binding element with a property has a name")),
        },
        None => member_type,
    };
    let t = state.checker.get_non_nullable_type(t);
    state.checker.get_signatures_of_type_exported(t, SignatureKind::Call).iter().any(|&signature| {
        signature.target().is_some() && {
            let returned = state.checker.get_return_type_of_signature_exported(signature);
            is_lua_tuple_type(state, returned)
                && has_single_value_declaration(state, signature, node, Some(receiver_type))
        }
    })
}

/// `addIndexDiagnostics`: macros and methods indexed without a call, `prototype`, and `length` of tuples.
pub fn add_index_diagnostics(
    state: &mut TransformState<'_>,
    node: P<Node>,
    member_type: P<Type>,
    receiver_type: P<Type>,
) {
    let symbol = get_first_defined_symbol(state, member_type);
    let is_property_call_macro =
        symbol.is_some_and(|s| state.macro_manager.get_property_call_macro(state.checker, s).is_some());
    if is_property_call_macro
        || (!is_valid_method_index_without_call(state, skip_upwards(node)) && is_method(state, node))
    {
        state.add_diagnostic(errors::no_index_without_call(node));
    } else if hides_single_value(state, node, member_type, receiver_type) {
        state.add_diagnostic(errors::no_lua_tuple_type_argument(node));
    }

    if tsrs_ast::is_prototype_access(node) {
        state.add_diagnostic(errors::no_prototype(node));
    }

    if is_possibly_type(state, receiver_type, &[&is_tuple]) {
        if node.kind() == Kind::PropertyAccessExpression && node.as_property_access_expression().name.text() == "length"
        {
            state.add_diagnostic(errors::no_length_index_in_tuples(node));
        }

        if tsrs_ast::is_property_name(node) && is_length_property_name(state, node) {
            state.add_diagnostic(errors::no_length_index_in_tuples(node));
        }

        if node.kind() == Kind::ElementAccessExpression {
            let argument_type = state.get_type(node.as_element_access_expression().argument_expression);
            if is_possibly_type(state, argument_type, &[&is_length_literal]) {
                state.add_diagnostic(errors::no_length_index_in_tuples(node));
            }
        }
    }
}
