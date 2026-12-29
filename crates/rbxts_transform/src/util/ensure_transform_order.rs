//! `util/ensureTransformOrder.ts`: transform expressions left to right, capturing a value in a temporary when a
//! later expression's prerequisites could change it.

use rbxts_luau::{Effects, Expr, Stmt};
use tsrs_ast::Node;
use tsrs_core::P;

use crate::classes::prereqs::Prereqs;
use crate::classes::transform_state::TransformState;
use crate::nodes::expressions::transform_expression::transform_expression;
use crate::util::evaluation::effects::{
    add_effects, effects_commute, get_effects, get_effects_of_statements, get_jsx_effects,
    get_jsx_effects_of_statements, is_late_read,
};

/// A transform of one node into an expression with prerequisites.
pub type Transformer<'f> = &'f mut dyn FnMut(&mut TransformState<'_>, &mut Prereqs, P<Node>) -> Expr;

/// `ensureTransformOrder` with `transformExpression`.
pub fn ensure_transform_order(state: &mut TransformState<'_>, prereqs: &mut Prereqs, nodes: &[P<Node>]) -> Vec<Expr> {
    ensure_transform_order_with(state, prereqs, nodes, &mut |state, prereqs, node| {
        transform_expression(state, prereqs, node)
    })
}

/// `ensureTransformOrder` with a custom transformer.
pub fn ensure_transform_order_with(
    state: &mut TransformState<'_>,
    prereqs: &mut Prereqs,
    nodes: &[P<Node>],
    transformer: Transformer<'_>,
) -> Vec<Expr> {
    transform_ordered(state, prereqs, nodes, transformer, Operands::Values)
}

/// `ensureTransformOrder` for a JSX element's tag, props and children, by [`get_jsx_effects`]: a Roblox datatype
/// (`UDim2.fromScale(…)`) forces no capture.
pub fn ensure_jsx_order(
    state: &mut TransformState<'_>,
    prereqs: &mut Prereqs,
    nodes: &[P<Node>],
    transformer: Transformer<'_>,
) -> Vec<Expr> {
    transform_ordered(state, prereqs, nodes, transformer, Operands::Jsx)
}

/// `transformArguments`: a call's arguments, whose registers Luau can read after later inline arguments ran.
pub fn transform_arguments(state: &mut TransformState<'_>, prereqs: &mut Prereqs, nodes: &[P<Node>]) -> Vec<Expr> {
    let mut transformer =
        |state: &mut TransformState<'_>, prereqs: &mut Prereqs, node| transform_expression(state, prereqs, node);
    transform_ordered(state, prereqs, nodes, &mut transformer, Operands::Arguments)
}

/// What the ordered expressions are.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Operands {
    Values,
    Arguments,
    Jsx,
}

fn transform_ordered(
    state: &mut TransformState<'_>,
    prereqs: &mut Prereqs,
    nodes: &[P<Node>],
    transformer: Transformer<'_>,
    operands: Operands,
) -> Vec<Expr> {
    let infos: Vec<(Expr, Vec<Stmt>)> = nodes
        .iter()
        .map(|&node| {
            let mut expression_prereqs = Prereqs::new();
            let expression = transformer(state, &mut expression_prereqs, node);
            (expression, expression_prereqs.statements)
        })
        .collect();
    let (effects_of, effects_of_statements): (fn(&Expr) -> Effects, fn(&[Stmt]) -> Effects) = match operands {
        Operands::Jsx => (get_jsx_effects, get_jsx_effects_of_statements),
        Operands::Values | Operands::Arguments => (get_effects, get_effects_of_statements),
    };
    let mut captures = vec![false; infos.len()];
    // hoisted work crosses every earlier operand, but inline work only crosses registers that Luau can read directly
    // at the consuming instruction
    let mut hoisted = Effects::none();
    let mut argument_effects = Effects::none();
    for (i, (expression, prereq_statements)) in infos.iter().enumerate().rev() {
        let effects = effects_of(expression);
        let later = if operands == Operands::Arguments && is_late_read(expression) { &argument_effects } else { &hoisted };
        captures[i] = !effects_commute(&effects, later);
        if captures[i] {
            add_effects(&mut hoisted, &effects);
        }
        let prereq_effects = effects_of_statements(prereq_statements);
        add_effects(&mut hoisted, &prereq_effects);
        add_effects(&mut argument_effects, &prereq_effects);
        add_effects(&mut argument_effects, &effects);
    }
    let mut result = Vec::with_capacity(infos.len());
    for ((expression, prereq_statements), capture) in infos.into_iter().zip(captures) {
        prereqs.push_list(prereq_statements);
        result.push(if capture { prereqs.push_to_var(expression, "exp") } else { expression });
    }
    result
}
