//! `nodes/binding/transformOptimizedArrayAssignmentPattern.ts`: `[a, b.c] = [x, y]` and `[a, b.c] = call()` without
//! a table: one parallel assignment where the order of evaluation allows it, else one assignment per destination.

use rbxts_luau::{
    AnyIdentifier, Assignment, AssignmentOperator, BinaryOperator, Effects, Expr, Stmt, TemporaryIdentifier, create,
};
use tsrs_ast::{Kind, Node};
use tsrs_core::P;

use crate::classes::prereqs::{Prereqs, is_same_temp, temp_id};
use crate::classes::transform_state::TransformState;
use crate::nodes::binding::transform_assignment_pattern_element::{
    transform_assignment_pattern_element, transform_assignment_pattern_target,
};
use crate::nodes::expressions::transform_expression::transform_expression;
use crate::nodes::transform_initializer::create_initializer;
use crate::nodes::transform_writable::transform_writable_expression;
use crate::util::evaluation::effects::{
    add_effects, can_discard, effects_commute, get_effects, get_effects_of_statements, get_write_effects, is_captured,
    is_late_read,
};
use crate::util::traversal::skip_downwards;
use crate::util::wrap_expression_statement::wrap_expression_statement;

/// Why a destination takes nothing from its value.
#[derive(Clone, Copy, PartialEq, Eq)]
enum SkipValue {
    /// A hole in the pattern.
    Omitted,
    /// The value is a literal `nil`, so the default is assigned.
    Default,
}

/// One element of the pattern.
struct Destination {
    /// Evaluates the target's receiver and key.
    before: Vec<Stmt>,
    /// What to assign to.
    target: Expr,
    /// The temporary `target` is, for a hole, a default or a nested pattern.
    binding: Option<TemporaryIdentifier>,
    /// Applies the default and the nested pattern, from `binding`.
    after: Vec<Stmt>,
    skip_value: Option<SkipValue>,
    /// What evaluating the target's receiver and key does.
    address: Effects,
    /// The value, where a literal default changed it.
    value: Option<Expr>,
}

fn transform_destination(state: &mut TransformState<'_>, mut element: P<Node>, source: Option<&Expr>) -> Destination {
    let mut before = Prereqs::new();
    let mut after = Prereqs::new();
    let mut binding = None;
    let mut skip_value = (element.kind() == Kind::OmittedExpression).then_some(SkipValue::Omitted);
    let mut value_prereqs = Prereqs::new();
    let mut value = None;

    if element.kind() == Kind::BinaryExpression {
        let binary = element.as_binary_expression();
        let mut fallback_prereqs = Prereqs::new();
        let fallback = transform_expression(state, &mut fallback_prereqs, skip_downwards(binary.right()));
        element = skip_downwards(binary.left);

        match source {
            Some(source) if source.is_simple_primitive() => {
                // a known nil runs its default at the destination, after earlier stores
                if matches!(source, Expr::Nil) {
                    transform_assignment_pattern_element(state, &mut after, element, fallback_prereqs, fallback, None);
                    skip_value = Some(SkipValue::Default);
                }
            }
            // a literal default can be selected while reading the right-hand side without re-evaluating a call
            Some(source)
                if source.is_any_identifier()
                    && fallback.is_simple_primitive()
                    && fallback_prereqs.statements.is_empty() =>
            {
                let condition = create::binary(source.clone(), BinaryOperator::Eq, Expr::Nil);
                value = Some(create::if_expr(condition, fallback, source.clone()));
            }
            _ => {
                let id = temp_id("binding");
                value_prereqs.push(create_initializer(id.clone().into(), fallback_prereqs, fallback));
                binding = Some(id);
            }
        }
    }

    let nested = matches!(element.kind(), Kind::ArrayLiteralExpression | Kind::ObjectLiteralExpression);
    if skip_value.is_some() {
        binding = Some(temp_id(""));
    } else if binding.is_some() || nested {
        let id = binding.get_or_insert_with(|| temp_id("binding")).clone();
        transform_assignment_pattern_target(state, &mut after, element, value_prereqs, id.into());
    }

    let target = match &binding {
        Some(id) => id.clone().into(),
        None => transform_writable_expression(state, &mut before, element, false),
    };
    let mut address = get_effects_of_statements(&before.statements);
    match &target {
        Expr::PropertyAccess(access) => add_effects(&mut address, &get_effects(&access.expression)),
        Expr::ComputedIndex(access) => {
            add_effects(&mut address, &get_effects(&access.expression));
            add_effects(&mut address, &get_effects(&access.index));
        }
        _ => {}
    }
    Destination { before: before.statements, target, binding, after: after.statements, skip_value, address, value }
}

/// `getParallelSetup`: a parallel assignment resolves all destinations before performing its member stores. The
/// effects of resolving them, when that gives the same result as one destination after the other.
fn get_parallel_setup(targets: &[Destination]) -> Option<Effects> {
    let mut setup = Effects::none();
    let mut stores = Effects::none();
    for destination in targets {
        if destination.skip_value == Some(SkipValue::Omitted) {
            continue;
        }
        if destination.binding.is_some() || !effects_commute(&destination.address, &stores) {
            return None;
        }

        // Luau can set a local before an earlier __newindex handler observes it
        if stores.writes_heap && is_captured(&destination.target) {
            return None;
        }

        add_effects(&mut setup, &destination.address);
        add_effects(&mut stores, &get_write_effects(&destination.target));
    }
    Some(setup)
}

/// One expression of the right-hand side.
struct Value {
    expression: Expr,
    /// How many destinations it supplies: a final call supplies all that remain.
    count: usize,
    /// No destination takes it.
    discard: bool,
    /// It is evaluated before the destinations, into a temporary.
    capture: bool,
}

fn plan_values(targets: &[Destination], expressions: Vec<Expr>, parallel_setup: Option<&Effects>) -> Vec<Value> {
    let mut earlier = Effects::none();
    let mut prior_member = false;
    let last = expressions.len().wrapping_sub(1);
    // with each value's effects, and whether Luau reads its register at the store
    let mut values: Vec<(Value, Effects, bool)> = Vec::with_capacity(expressions.len());
    for (i, source) in expressions.into_iter().enumerate() {
        let destination = targets.get(i);
        let expression = destination.and_then(|destination| destination.value.clone()).unwrap_or(source);
        let effects = get_effects(&expression);
        // a final call can supply multiple values across separate stores
        let count = if destination.is_some() && i == last && expression.is_call() { targets.len() - i } else { 1 };
        let discard = destination.is_none_or(|destination| destination.skip_value.is_some() && count == 1);
        let mut capture = false;
        let mut late_read = false;

        match (destination, parallel_setup) {
            (Some(destination), None) => {
                add_effects(&mut earlier, &destination.address);
                capture = count > 1 || !effects_commute(&effects, &earlier);
                add_effects(&mut earlier, &get_write_effects(&destination.target));
                add_effects(&mut earlier, &get_effects_of_statements(&destination.after));
            }
            (Some(destination), Some(setup)) => {
                // Luau protects direct reads in swaps, but a later call can observe an early local store
                capture = !effects_commute(&effects, setup)
                    || (!is_late_read(&expression) && !effects_commute(&effects, &earlier));

                if destination.target.is_any_identifier() {
                    if is_captured(&destination.target) {
                        add_effects(&mut earlier, &get_write_effects(&destination.target));
                    }
                } else {
                    // a member store can read a local after earlier __newindex handlers
                    late_read = is_late_read(&expression);
                    capture |= late_read && prior_member && !effects_commute(&effects, &Effects::unknown());
                    prior_member = true;
                }
            }
            (None, _) => {}
        }
        values.push((Value { expression, count, discard, capture }, effects, late_read));
    }

    // a capture moves ahead of all preceding values; a late read must also cross later inline calls
    let mut hoisted = Effects::none();
    let mut later = Effects::none();
    for (value, effects, late_read) in values.iter_mut().rev() {
        value.capture = if value.discard {
            !can_discard(effects)
        } else {
            value.capture || !effects_commute(effects, if *late_read { &later } else { &hoisted })
        };
        if value.capture {
            add_effects(&mut hoisted, effects);
        }
        add_effects(&mut later, effects);
    }
    values.into_iter().map(|(value, ..)| value).collect()
}

/// `transformOptimizedArrayAssignmentPattern`: assigns the values of `rhs`, the last of which can be a call that
/// returns several, to the elements of a pattern without a spread element.
pub fn transform_optimized_array_assignment_pattern(
    state: &mut TransformState<'_>,
    prereqs: &mut Prereqs,
    assignment_pattern: P<Node>,
    rhs: Vec<Expr>,
) {
    let elements = assignment_pattern.elements();
    let targets: Vec<Destination> =
        elements.iter().enumerate().map(|(i, &element)| transform_destination(state, element, rhs.get(i))).collect();
    let parallel_setup = get_parallel_setup(&targets);
    let values = plan_values(&targets, rhs, parallel_setup.as_ref());

    // only an inline multiple return needs positional placeholders
    let spread = values.iter().position(|value| value.count > 1 && !value.capture);
    let mut rhs_values: Vec<Expr> = Vec::new();
    for (i, Value { expression, count, discard, capture }) in values.into_iter().enumerate() {
        if discard {
            if capture {
                prereqs.push_list(wrap_expression_statement(expression));
            }
            rhs_values.push(Expr::Nil);
        } else if capture {
            let ids: Vec<TemporaryIdentifier> = targets[i..i + count]
                .iter()
                .map(|destination| destination.binding.clone().unwrap_or_else(|| temp_id("binding")))
                .collect();
            prereqs.push(create::locals(ids.iter().cloned().map(AnyIdentifier::Temporary).collect(), vec![expression]));
            rhs_values.extend(ids.into_iter().map(Expr::TemporaryIdentifier));
        } else {
            rhs_values.push(expression);
        }
    }
    let mut rhs_values = rhs_values.into_iter();

    if parallel_setup.is_some() {
        let mut left = Vec::new();
        let mut right = Vec::new();
        let mut holes = Vec::new();
        for (i, destination) in targets.into_iter().enumerate() {
            let value = rhs_values.next().unwrap_or(Expr::Nil);
            if destination.skip_value.is_some() && spread.is_none_or(|spread| i < spread) {
                continue;
            }
            prereqs.push_list(destination.before);
            holes.extend(destination.binding.map(AnyIdentifier::Temporary));
            left.push(destination.target);
            if spread.is_none_or(|spread| i <= spread) {
                right.push(value);
            }
        }
        // rbxts-rs: fixes roblox-ts never declaring a hole's temporary: `[, q, , p] = tup()` wrote the globals `_` and
        // `_1`
        if !holes.is_empty() {
            prereqs.push(create::locals(holes, Vec::new()));
        }
        if !left.is_empty() {
            prereqs.push(Stmt::Assignment(Box::new(Assignment { left, operator: AssignmentOperator::Assign, right })));
        }
        return;
    }

    for destination in targets {
        prereqs.push_list(destination.before);
        let value = rhs_values.next().unwrap_or(Expr::Nil);
        match destination.binding {
            None => prereqs.push(create::assignment(destination.target, AssignmentOperator::Assign, value)),
            Some(binding) if destination.skip_value.is_none() && !is_same_temp(&destination.target, &value) => {
                prereqs.push(create::local(binding, Some(value)));
            }
            Some(_) => {}
        }
        prereqs.push_list(destination.after);
    }
}
