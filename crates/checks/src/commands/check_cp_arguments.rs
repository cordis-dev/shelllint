// SPDX-License-Identifier: GPL-3.0-or-later
// Port of ShellCheck src/ShellCheck/Checks/Commands.hs `checkCpArguments`, lines 1402-1405 (5e068a5)

use shelllint_analyzer::analyzerlib::{Comments, Params};
use shelllint_analyzer::api::{CheckEntry, CheckKind, CommandName};
use shelllint_core::ast::Id;

use crate::support::missing_destination;

pub(crate) static ENTRY: CheckEntry = CheckEntry {
    module: "Checks/Commands.hs",
    name: "checkCpArguments",
    registry: "command",
    order: 33,
    optional: None,
    kind: CheckKind::Command(CommandName::Basename("cp"), check),
};

fn check(p: &Params<'_>, t: Id, c: &mut Comments) {
    missing_destination(f, p.ast, t, c);
}

fn f(t: Id, c: &mut Comments) {
    c.err(t, 2225, "This cp has no destination. Check the arguments.");
}
