// SPDX-License-Identifier: GPL-3.0-or-later
// Port of ShellCheck src/ShellCheck/Analytics.hs `checkComparisonWithLeadingX`, lines 4553-4584 (e11f964)

use shelllint_analyzer::analyzerlib::{Comments, Params};
use shelllint_analyzer::api::{CheckEntry, CheckKind};
use shelllint_core::ast::{ConditionType, Id, Token};
use shelllint_core::astlib::{
    get_leading_unquoted_string, get_literal_string, get_word_parts, is_array_expansion, is_quotes,
    may_become_multiple_args,
};
use shelllint_core::interface::Replacement;

use crate::support::{fix_unless_risky, fix_with, replace_start};

pub(crate) static ENTRY: CheckEntry = CheckEntry {
    module: "Analytics.hs",
    name: "checkComparisonWithLeadingX",
    registry: "node",
    order: 91,
    optional: None,
    kind: CheckKind::Node(check_comparison_with_leading_x),
};

fn check_comparison_with_leading_x(p: &Params<'_>, t: Id, c: &mut Comments) {
    match p.ast.get(t) {
        Token::TC_Binary(_, op, lhs, rhs) if matches!(op.as_str(), "=" | "==" | "!=") => {
            check(p, c, *lhs, *rhs);
        }
        Token::T_SimpleCommand(_, words) => {
            if let &[cmd, lhs, op, rhs] = &words[..] {
                if get_literal_string(p.ast, cmd).as_deref() == Some("test")
                    && matches!(get_literal_string(p.ast, op).as_deref(), Some("=" | "==" | "!="))
                {
                    check(p, c, lhs, rhs);
                }
            }
        }
        _ => {}
    }
}

const MSG: &str = "Avoid x-prefix in comparisons as it no longer serves a purpose.";

fn check(p: &Params<'_>, c: &mut Comments, lhs: Id, rhs: Id) {
    let Some((lx, l)) = fix_leading_x(p, lhs) else { return };
    let Some((rx, r)) = fix_leading_x(p, rhs) else { return };
    // DIVERGENCE: `--safe-fixes`. `"X$a" = "xfoo"` is never true, but would be without the prefixes.
    // The prefix still protects an unquoted expansion, and a value like `!` or `(` in a
    // `[ ... -a ... ]` test.
    let risky = || {
        lx != rx || !prefix_removable(p, lhs) || !prefix_removable(p, rhs) || in_compound_single_bracket(p, lhs)
    };
    let fix = fix_unless_risky(p, risky, fix_with(vec![l, r]));
    c.style_with_fix(lhs, 2268, MSG, fix);
}

/// Whether removing this side's prefix keeps its value and keeps it a single word.
fn prefix_removable(p: &Params<'_>, side: Id) -> bool {
    all_quoted(p, side) && !has_array_expansion(p, side) && x_as_written(p, side) && plain_after_x(p, side)
}

/// Whether every expansion in the word is double-quoted, so removing the prefix
/// can't make it split, glob or vanish.
fn all_quoted(p: &Params<'_>, word: Id) -> bool {
    match p.ast.get(word) {
        Token::T_NormalWord(parts) => parts
            .iter()
            .all(|&part| matches!(p.ast.get(part), Token::T_Literal(_)) || is_quotes(p.ast, part)),
        _ => false,
    }
}

/// Whether the word has `"$@"`, `"${a[@]}"` or `"${!pre@}"`, which give no word when
/// empty and several words otherwise. Any quoted `${!...}` counts, since `${!ref}`
/// with `ref=@` is `"$@"`.
fn has_array_expansion(p: &Params<'_>, word: Id) -> bool {
    get_word_parts(p.ast, word).into_iter().any(|part| is_array_expansion(p.ast, part))
        || may_become_multiple_args(p.ast, word)
}

/// Whether an unquoted first part is written as is, so the fix removes the `x` itself.
/// In `\xfoo` the source starts with the backslash, and the fix would remove that instead.
fn x_as_written(p: &Params<'_>, word: Id) -> bool {
    let Some(&first) = get_word_parts(p.ast, word).first() else { return true };
    let Token::T_Literal(s) = p.ast.get(first) else { return true };
    let (start, end) = p.ast.span(first);
    start.line == end.line && (end.column - start.column) as usize == s.chars().count()
}

/// Whether the unquoted text that follows the removed `x` can start a word as is.
/// Without the prefix, `x~` would expand to `$HOME`, `x#a` would start a comment
/// and, in zsh, `x=ls` would expand to a path. An escape such as `x\~` reads as
/// the bare character here, so it is refused too.
fn plain_after_x(p: &Params<'_>, word: Id) -> bool {
    get_leading_unquoted_string(p.ast, word)
        .and_then(|s| s.chars().nth(1))
        .is_none_or(|c| c.is_alphanumeric() || "_./,:+@%".contains(c))
}

/// Whether the comparison is part of a larger `[ ... ]` test, such as `-a`, `-o`, `!` or `\( \)`,
/// where `test` can take a value like `!` or `(` without the prefix as an operator.
fn in_compound_single_bracket(p: &Params<'_>, side: Id) -> bool {
    let Some(cmp) = p.ast.parent(side) else { return false };
    if !matches!(p.ast.get(cmp), Token::TC_Binary(ConditionType::SingleBracket, ..)) {
        return false;
    }
    p.ast.parent(cmp).is_some_and(|up| {
        matches!(p.ast.get(up), Token::TC_And(..) | Token::TC_Or(..) | Token::TC_Group(..) | Token::TC_Unary(..))
    })
}

/// The fix that removes one side's prefix, and the `x` or `X` it removes.
fn fix_leading_x(p: &Params<'_>, token: Id) -> Option<(char, Replacement)> {
    let parts = get_word_parts(p.ast, token);
    let &first = parts.first()?;
    let leading_x = |s: &str| s.chars().next().filter(|c| c.to_lowercase().eq(['x']));
    match p.ast.get(first) {
        Token::T_Literal(s) => {
            let x = leading_x(s)?;
            // The side is a single, unquoted x or X, so we have to quote
            if let Token::T_NormalWord(l) = p.ast.get(token) {
                if let &[only] = &l[..] {
                    if let Token::T_Literal(s1) = p.ast.get(only) {
                        if s1.chars().count() == 1 {
                            return Some((x, replace_start(only, p, 1, "\"\"")));
                        }
                    }
                }
            }
            // Otherwise we can just delete it
            Some((x, replace_start(first, p, 1, "")))
        }
        Token::T_SingleQuoted(s) => {
            let x = leading_x(s)?;
            // Replace the single quote and the character x or X
            Some((x, replace_start(first, p, 2, "'")))
        }
        _ => None,
    }
}
