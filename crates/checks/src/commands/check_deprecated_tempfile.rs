// SPDX-License-Identifier: GPL-3.0-or-later
// Port of ShellCheck src/ShellCheck/Checks/Commands.hs `checkDeprecatedTempfile`, lines 1168-1170 (5e068a5)

use shelllint_analyzer::analyzerlib::{Comments, Params};
use shelllint_analyzer::api::{CheckEntry, CheckKind, CommandName};
use shelllint_core::ast::Id;
use shelllint_core::astlib::get_command_token_or_this;

pub(crate) static ENTRY: CheckEntry = CheckEntry {
    module: "Checks/Commands.hs",
    name: "checkDeprecatedTempfile",
    registry: "command",
    order: 26,
    optional: None,
    kind: CheckKind::Command(CommandName::Basename("tempfile"), check_deprecated_tempfile),
};

fn check_deprecated_tempfile(p: &Params<'_>, t: Id, c: &mut Comments) {
    c.warn(get_command_token_or_this(p.ast, t), 2186, "tempfile is deprecated. Use mktemp instead.");
}
