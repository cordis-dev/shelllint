// SPDX-License-Identifier: GPL-3.0-or-later
// Port of ShellCheck src/ShellCheck/Checks/Commands.hs `checkUnsetGlobs`, lines 1060-1066 (5e068a5)

use shelllint_analyzer::analyzerlib::{Comments, Params};
use shelllint_analyzer::api::{CheckEntry, CheckKind, CommandName};
use shelllint_core::ast::Id;
use shelllint_core::astlib::{arguments, is_glob};

pub(crate) static ENTRY: CheckEntry = CheckEntry {
    module: "Checks/Commands.hs",
    name: "checkUnsetGlobs",
    registry: "command",
    order: 21,
    optional: None,
    kind: CheckKind::Command(CommandName::Exactly("unset"), check_unset_globs),
};

/// `mapM_ check . arguments`
fn check_unset_globs(p: &Params<'_>, t: Id, c: &mut Comments) {
    for arg in arguments(p.ast, t) {
        check(p, arg, c);
    }
}

fn check(p: &Params<'_>, arg: Id, c: &mut Comments) {
    if is_glob(p.ast, arg) {
        c.warn(arg, 2184, "Quote arguments to unset so they're not glob expanded.");
    }
}
