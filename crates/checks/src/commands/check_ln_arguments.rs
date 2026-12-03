// SPDX-License-Identifier: GPL-3.0-or-later
// Port of ShellCheck src/ShellCheck/Checks/Commands.hs `checkLnArguments`, lines 1406-1410 (5e068a5)

use shelllint_analyzer::analyzerlib::{Comments, Params};
use shelllint_analyzer::api::{CheckEntry, CheckKind, CommandName};
use shelllint_core::ast::Id;

use crate::support::missing_destination;

pub(crate) static ENTRY: CheckEntry = CheckEntry {
    module: "Checks/Commands.hs",
    name: "checkLnArguments",
    registry: "command",
    order: 34,
    optional: None,
    kind: CheckKind::Command(CommandName::Basename("ln"), check),
};

fn check(p: &Params<'_>, t: Id, c: &mut Comments) {
    missing_destination(f, p.ast, t, c);
}

fn f(t: Id, c: &mut Comments) {
    c.warn(t, 2226, "This ln has no destination. Check the arguments, or specify '.' explicitly.");
}
