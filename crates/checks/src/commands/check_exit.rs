// SPDX-License-Identifier: GPL-3.0-or-later
// Port of ShellCheck src/ShellCheck/Checks/Commands.hs `checkExit`, lines 580-581 (5e068a5)

use shelllint_analyzer::analyzerlib::{Comments, Params};
use shelllint_analyzer::api::{CheckEntry, CheckKind, CommandName};
use shelllint_core::ast::Id;

use crate::support::return_or_exit;

pub(crate) static ENTRY: CheckEntry = CheckEntry {
    module: "Checks/Commands.hs",
    name: "checkExit",
    registry: "command",
    order: 6,
    optional: None,
    kind: CheckKind::Command(CommandName::Exactly("exit"), check_exit),
};

fn check_exit(p: &Params<'_>, t: Id, c: &mut Comments) {
    return_or_exit(true, p, t, c);
}
