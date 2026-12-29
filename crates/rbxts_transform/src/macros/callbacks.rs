//! rbxts-rs: the function written as the callback of an array method (`list.map((item) => item.price)`). roblox-ts stores
//! it and calls it for every item with the item, its index and the list. Here it is only given what it takes, and a
//! small one becomes the body of the loop: half the time in Studio and up to 40 % less in a live game, whose Luau
//! inlines small functions itself but still makes the function each time. A longer one gains nothing there.

use rbxts_luau::evaluation::node::{LuauNode, for_each_child};
use rbxts_luau::{
    AnyIdentifier, BinaryOperator, Expr, FunctionExpression, Stmt, TemporaryIdentifier, UnaryOperator, create,
};
use rustc_hash::FxHashMap;

use crate::classes::prereqs::temp_id;
use crate::util::evaluation::facts::mark_constant_reference;
use crate::util::evaluation::substitute::substitute_stmt;
use crate::util::offset::offset;
use crate::util::wrap_expression_statement::wrap_expression_statement;

/// The methods whose expansion is a loop `for k, v in list` that calls the callback first, with `(v, k - 1, list)`.
const LOOPS: [&str; 8] = [
    "ReadonlyArray.every",
    "ReadonlyArray.filter",
    "ReadonlyArray.find",
    "ReadonlyArray.findIndex",
    "ReadonlyArray.forEach",
    "ReadonlyArray.map",
    "ReadonlyArray.mapFiltered",
    "ReadonlyArray.some",
];

/// The largest callback, in nodes of the syntax tree, that becomes the body of its loop.
const SMALL: usize = 40;

/// A callback that is written into the loop: it stands for `id` until the loop is there.
pub struct InlineCallback {
    id: TemporaryIdentifier,
    function: FunctionExpression,
}

/// The number of arguments a written callback of `method` takes, if the loop can leave the others out.
pub fn argument_count(method: &str, callback: &Expr) -> Option<usize> {
    match callback {
        Expr::Function(function) if LOOPS.contains(&method) && !function.has_dot_dot_dot => {
            Some(function.parameters.len())
        }
        _ => None,
    }
}

/// Takes a small callback out of the macro's operands, for [`InlineCallback::write`] once the macro is expanded.
pub fn take_small(callback: &mut Expr) -> Option<InlineCallback> {
    let Expr::Function(function) = &*callback else { return None };
    if function.parameters.len() > 2 || !is_small(function) {
        return None;
    }
    let id = temp_id("callback");
    let mut stand_in = Expr::TemporaryIdentifier(id.clone());
    mark_constant_reference(&mut stand_in);
    let Expr::Function(function) = std::mem::replace(callback, stand_in) else { unreachable!() };
    Some(InlineCallback { id, function: *function })
}

/// Whether the function can stand in a loop: small, with no `return` but the last statement, and with parameters that
/// it does not write to.
fn is_small(function: &FunctionExpression) -> bool {
    struct Walk<'a> {
        parameters: &'a [AnyIdentifier],
        nodes: usize,
        fits: bool,
    }
    fn walk(node: LuauNode<'_>, walk_state: &mut Walk<'_>, nested: bool) {
        walk_state.nodes += 1;
        match node {
            LuauNode::Stmt(Stmt::Return(_)) if !nested => walk_state.fits = false,
            LuauNode::Stmt(Stmt::Assignment(assignment)) => {
                let is_parameter = |target: &Expr| walk_state.parameters.iter().any(|p| is_reference(target, p));
                if assignment.left.iter().any(is_parameter) {
                    walk_state.fits = false;
                }
            }
            _ => {}
        }
        let nested = nested
            || matches!(
                node,
                LuauNode::Expr(Expr::Function(_))
                    | LuauNode::Stmt(Stmt::FunctionDeclaration(_) | Stmt::MethodDeclaration(_))
            );
        if walk_state.fits && walk_state.nodes <= SMALL {
            for_each_child(node, &mut |child| walk(child, walk_state, nested));
        }
    }
    let mut state = Walk { parameters: &function.parameters, nodes: 0, fits: true };
    let (last, rest) = match function.statements.split_last() {
        Some((Stmt::Return(last), rest)) => (Some(last), rest),
        _ => (None, &function.statements[..]),
    };
    for statement in rest {
        walk(LuauNode::Stmt(statement), &mut state, false);
    }
    for value in last.iter().flat_map(|last| &last.expressions) {
        walk(LuauNode::Expr(value), &mut state, false);
    }
    state.fits && state.nodes <= SMALL && last.is_none_or(|last| last.expressions.len() == 1)
}

fn is_reference(expression: &Expr, id: &AnyIdentifier) -> bool {
    match (expression, id) {
        (Expr::Identifier(a), AnyIdentifier::Identifier(b)) => a.name == b.name,
        (Expr::TemporaryIdentifier(a), AnyIdentifier::Temporary(b)) => a.id == b.id,
        _ => false,
    }
}

/// The call of the callback `id` in a statement of a loop's body.
fn call_in(statement: &mut Stmt, id: u32) -> Option<&mut Expr> {
    match statement {
        Stmt::Call(call) => callback_call(call, id),
        Stmt::VariableDeclaration(declaration) => callback_call(declaration.right.first_mut()?, id),
        Stmt::Assignment(assignment) => callback_call(assignment.right.first_mut()?, id),
        Stmt::If(branch) => callback_call(&mut branch.condition, id),
        _ => None,
    }
}

fn callback_call(expression: &mut Expr, id: u32) -> Option<&mut Expr> {
    match expression {
        Expr::Call(call) if matches!(&call.expression, Expr::TemporaryIdentifier(t) if t.id == id) => Some(expression),
        Expr::Binary(binary) => callback_call(&mut binary.left, id),
        Expr::Unary(unary) => callback_call(&mut unary.expression, id),
        _ => None,
    }
}

/// Leaves out the arguments after the first `count` where the expansion calls the callback `id`.
pub fn drop_arguments(statements: &mut [Stmt], id: u32, count: usize) {
    for statement in statements {
        if let Stmt::For(the_loop) = statement
            && let Some(Expr::Call(call)) = the_loop.statements.first_mut().and_then(|first| call_in(first, id))
        {
            call.args.truncate(count);
        }
    }
}

impl InlineCallback {
    /// Puts the callback in the place of its call in the loop.
    pub fn write(self, statements: &mut [Stmt]) {
        let id = self.id.id;
        let the_loop = statements.iter_mut().find_map(|statement| match statement {
            Stmt::For(the_loop) => {
                the_loop.statements.first_mut().is_some_and(|first| call_in(first, id).is_some()).then_some(the_loop)
            }
            _ => None,
        });
        let the_loop = the_loop.expect("the macro calls its callback in a loop");
        let [AnyIdentifier::Temporary(key), AnyIdentifier::Temporary(value)] = &the_loop.ids[..] else {
            panic!("the loop has a key and a value");
        };
        let (key, value) = (key.clone(), value.clone());
        let FunctionExpression { parameters, statements: mut body, .. } = self.function;
        let result = match body.last() {
            Some(Stmt::Return(_)) => match body.pop() {
                Some(Stmt::Return(last)) => last.expressions.into_iter().next(),
                _ => unreachable!(),
            },
            _ => None,
        };

        let mut parameters = parameters.into_iter();
        if let Some(item) = parameters.next() {
            // the loop's own uses of the item (`filter`, `find`) are not in the callback
            let replacements = FxHashMap::from_iter([(value.id, Expr::from(item.clone()))]);
            for statement in &mut the_loop.statements {
                substitute_stmt(statement, &replacements);
            }
            the_loop.ids[1] = item;
        }
        if let Some(index) = parameters.next() {
            body.insert(0, create::local(index, Some(offset(key.clone().into(), -1.0))));
        }

        let first = &mut the_loop.statements[0];
        if matches!(first, Stmt::Call(_)) {
            the_loop.statements.remove(0);
            body.extend(result.filter(|result| *result != Expr::Nil).into_iter().flat_map(wrap_expression_statement));
        } else {
            *call_in(first, id).expect("the call found above") = result.unwrap_or(Expr::Nil);
            if let Stmt::If(branch) = first {
                drop_comparison(&mut branch.condition);
            }
        }
        body.append(&mut the_loop.statements);
        the_loop.statements = body;

        let mut uses_key = false;
        for statement in &the_loop.statements {
            find_id(LuauNode::Stmt(statement), key.id, &mut uses_key);
        }
        if !uses_key {
            the_loop.ids[0] = create::any_id("_");
        }
    }
}

fn find_id(node: LuauNode<'_>, id: u32, found: &mut bool) {
    *found |= matches!(node, LuauNode::Expr(Expr::TemporaryIdentifier(t)) if t.id == id);
    for_each_child(node, &mut |child| find_id(child, id, found));
}

/// `a == b == true` is `a == b`: a callback may return `nil`, but a comparison never does.
fn drop_comparison(condition: &mut Expr) {
    fn is_boolean(expression: &Expr) -> bool {
        match expression {
            Expr::True | Expr::False => true,
            Expr::Unary(unary) => unary.operator == UnaryOperator::Not,
            Expr::Binary(binary) => match binary.operator {
                BinaryOperator::And | BinaryOperator::Or => is_boolean(&binary.left) && is_boolean(&binary.right),
                BinaryOperator::Eq
                | BinaryOperator::Ne
                | BinaryOperator::Lt
                | BinaryOperator::Le
                | BinaryOperator::Gt
                | BinaryOperator::Ge => true,
                _ => false,
            },
            Expr::Parenthesized(inner) => is_boolean(&inner.expression),
            _ => false,
        }
    }
    if let Expr::Binary(binary) = condition
        && binary.operator == BinaryOperator::Eq
        && binary.right == Expr::True
        && is_boolean(&binary.left)
    {
        *condition = std::mem::replace(&mut binary.left, Expr::Nil);
    }
}
