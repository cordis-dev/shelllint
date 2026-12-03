// SPDX-License-Identifier: GPL-3.0-or-later
// Port of ShellCheck src/ShellCheck/Checks/Commands.hs `checkEgrepSendsPipefail`, lines 433-434 (5e068a5)

use shelllint_analyzer::analyzerlib::{Comments, Params};
use shelllint_analyzer::api::{CheckEntry, CheckKind, CommandName};
use shelllint_core::ast::Id;

use crate::support::check_grep_sends_pipefail_impl;

pub(crate) static ENTRY: CheckEntry = CheckEntry {
    module: "Checks/Commands.hs",
    name: "checkEgrepSendsPipefail",
    registry: "command",
    order: 43,
    optional: None,
    kind: CheckKind::Command(CommandName::Basename("egrep"), check_egrep_sends_pipefail),
};

fn check_egrep_sends_pipefail(p: &Params<'_>, t: Id, c: &mut Comments) {
    check_grep_sends_pipefail_impl(p, t, c)
}
