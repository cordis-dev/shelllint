// SPDX-License-Identifier: GPL-3.0-or-later
// Port of ShellCheck src/ShellCheck/Analytics.hs `checkUnnecessaryParens`, lines 5344-5366 (e11f964)

use shelllint_analyzer::analyzerlib::{Comments, Params, find_first, parents};
use shelllint_analyzer::api::{CheckEntry, CheckKind};
use shelllint_core::ast::{Id, Token};

use crate::support::{fix_unless_risky, fix_with, replace_end, replace_start};

pub(crate) static ENTRY: CheckEntry = CheckEntry {
    module: "Analytics.hs",
    name: "checkUnnecessaryParens",
    registry: "node",
    order: 99,
    optional: None,
    kind: CheckKind::Node(check_unnecessary_parens),
};

fn check_unnecessary_parens(params: &Params<'_>, t: Id, c: &mut Comments) {
    let ast = params.ast;

    let fix = |id: Id| {
        fix_unless_risky(
            params,
            || in_array_index(params, id),
            fix_with(vec![
                replace_start(id, params, 1, ""), // Remove "("
                replace_end(id, params, 1, ""),   // Remove ")"
            ]),
        )
    };

    let check_leading = |c: &mut Comments, s: &str, t: Id| {
        if let Token::TA_Sequence(l) = ast.get(t) {
            if let &[id] = &l[..] {
                if let Token::TA_Parenthesis(_) = ast.get(id) {
                    c.style_with_fix(
                        id,
                        2323,
                        format!("{}. Prefer not wrapping in additional parentheses.", s),
                        fix(id),
                    );
                }
            }
        }
    };

    match ast.get(t) {
        Token::T_DollarArithmetic(t) => {
            check_leading(c, "$(( (x) )) is the same as $(( x ))", *t)
        }
        Token::T_ForArithmetic(x, y, z, _) => {
            for &t in &[*x, *y, *z] {
                check_leading(
                    c,
                    "for (((x); (y); (z))) is the same as for ((x; y; z))",
                    t,
                );
            }
        }
        Token::T_Assignment(_, _, idx, _) => {
            if let &[t] = &idx[..] {
                check_leading(c, "a[(x)] is the same as a[x]", t);
            }
        }
        Token::T_Arithmetic(t) => check_leading(c, "(( (x) )) is the same as (( x ))", *t),
        Token::TA_Parenthesis(inner) => {
            if let Token::TA_Sequence(l) = ast.get(*inner) {
                if let &[id] = &l[..] {
                    if let Token::TA_Parenthesis(_) = ast.get(id) {
                        c.style_with_fix(
                            id,
                            2322,
                            "In arithmetic contexts, ((x)) is the same as (x). Prefer only one layer of parentheses.",
                            fix(id),
                        );
                    }
                }
            }
        }
        _ => {}
    }
}

/// DIVERGENCE: `--safe-fixes`. An associative array index is a string, so `m[(k)]`
/// and `m[k]` are different keys, and the array may be declared in another file.
fn in_array_index(params: &Params<'_>, id: Id) -> bool {
    let is_index = |&a: &Id| match params.ast.get(a) {
        Token::TA_Variable(..) | Token::T_Assignment(..) | Token::T_IndexedElement(..) => Some(true),
        Token::T_DollarArithmetic(_) | Token::T_DollarBracket(_) | Token::T_Arithmetic(_) | Token::T_ForArithmetic(..) => {
            Some(false)
        }
        _ => None,
    };
    find_first(is_index, &parents(params, id)).is_some()
}
