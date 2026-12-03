// SPDX-License-Identifier: GPL-3.0-or-later
// Port of ShellCheck src/ShellCheck/Checks/Commands.hs `checkAliasesExpandEarly`, lines 1046-1054 (5e068a5)

use shelllint_analyzer::analyzerlib::{Comments, Params};
use shelllint_analyzer::api::{CheckEntry, CheckKind, CommandName};
use shelllint_core::ast::Id;
use shelllint_core::astlib::{arguments, get_word_parts, is_literal, oversimplify};

pub(crate) static ENTRY: CheckEntry = CheckEntry {
    module: "Checks/Commands.hs",
    name: "checkAliasesExpandEarly",
    registry: "command",
    order: 20,
    optional: None,
    kind: CheckKind::Command(CommandName::Exactly("alias"), check_aliases_expand_early),
};

fn check_aliases_expand_early(p: &Params<'_>, t: Id, c: &mut Comments) {
    for arg in arguments(p.ast, t) {
        check_arg(p, arg, c);
    }
}

fn check_arg(p: &Params<'_>, arg: Id, c: &mut Comments) {
    if oversimplify(p.ast, arg).concat().contains('=') {
        if let Some(x) = get_word_parts(p.ast, arg).into_iter().find(|&x| !is_literal(p.ast, x)) {
            c.warn(x, 2139, "This expands when defined, not when used. Consider escaping.");
        }
    }
}
