// SPDX-License-Identifier: GPL-3.0-or-later
// Port of ShellCheck src/ShellCheck/Checks/Commands.hs `checkDeprecatedEgrep`, lines 1172-1174 (5e068a5)

use shelllint_analyzer::analyzerlib::{Comments, Params};
use shelllint_analyzer::api::{CheckEntry, CheckKind, CommandName};
use shelllint_core::ast::Id;
use shelllint_core::astlib::get_command_token_or_this;

pub(crate) static ENTRY: CheckEntry = CheckEntry {
    module: "Checks/Commands.hs",
    name: "checkDeprecatedEgrep",
    registry: "command",
    order: 27,
    optional: None,
    kind: CheckKind::Command(CommandName::Basename("egrep"), check_deprecated_egrep),
};

fn check_deprecated_egrep(p: &Params<'_>, t: Id, c: &mut Comments) {
    c.info(
        get_command_token_or_this(p.ast, t),
        2196,
        "egrep is non-standard and deprecated. Use grep -E instead.",
    );
}
