// SPDX-License-Identifier: GPL-3.0-or-later
// Port of ShellCheck src/ShellCheck/Checks/Commands.hs `checkReturn`, lines 547-548 (5e068a5)

use shelllint_analyzer::analyzerlib::{Comments, Params};
use shelllint_analyzer::api::{CheckEntry, CheckKind, CommandName};
use shelllint_core::ast::Id;

use crate::support::return_or_exit;

pub(crate) static ENTRY: CheckEntry = CheckEntry {
    module: "Checks/Commands.hs",
    name: "checkReturn",
    registry: "command",
    order: 5,
    optional: None,
    kind: CheckKind::Command(CommandName::Exactly("return"), check_return),
};

fn check_return(p: &Params<'_>, t: Id, c: &mut Comments) {
    return_or_exit(false, p, t, c);
}
