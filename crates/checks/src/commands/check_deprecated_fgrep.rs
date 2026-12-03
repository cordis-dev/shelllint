// SPDX-License-Identifier: GPL-3.0-or-later
// Port of ShellCheck src/ShellCheck/Checks/Commands.hs `checkDeprecatedFgrep`, lines 1176-1178 (5e068a5)

use shelllint_analyzer::analyzerlib::{Comments, Params};
use shelllint_analyzer::api::{CheckEntry, CheckKind, CommandName};
use shelllint_core::ast::Id;
use shelllint_core::astlib::get_command_token_or_this;

pub(crate) static ENTRY: CheckEntry = CheckEntry {
    module: "Checks/Commands.hs",
    name: "checkDeprecatedFgrep",
    registry: "command",
    order: 28,
    optional: None,
    kind: CheckKind::Command(CommandName::Basename("fgrep"), check_deprecated_fgrep),
};

fn check_deprecated_fgrep(p: &Params<'_>, t: Id, c: &mut Comments) {
    c.info(
        get_command_token_or_this(p.ast, t),
        2197,
        "fgrep is non-standard and deprecated. Use grep -F instead.",
    );
}
