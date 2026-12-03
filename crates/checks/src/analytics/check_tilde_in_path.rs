// SPDX-License-Identifier: GPL-3.0-or-later
// Port of ShellCheck src/ShellCheck/Analytics.hs `checkTildeInPath`, lines 3123-3132 (5e068a5)

use shelllint_analyzer::analyzerlib::{Comments, Params};
use shelllint_analyzer::api::{CheckEntry, CheckKind};
use shelllint_core::ast::{AssignmentMode, Id, Token};
use shelllint_core::astlib::only_literal_string;

pub(crate) static ENTRY: CheckEntry = CheckEntry {
    module: "Analytics.hs",
    name: "checkTildeInPath",
    registry: "node",
    order: 64,
    optional: None,
    kind: CheckKind::Node(check_tilde_in_path),
};

// Match T_Assignment directly so PATH=… args of export/declare/typeset/local
// are covered, not only prefix assignments on a simple command.
fn check_tilde_in_path(p: &Params<'_>, id: Id, c: &mut Comments) {
    let Token::T_Assignment(AssignmentMode::Assign, name, indices, word) = p.ast.get(id) else {
        return;
    };
    if name != "PATH" || !indices.is_empty() {
        return;
    }
    let Token::T_NormalWord(parts) = p.ast.get(*word) else { return };
    if parts.iter().any(|&x| is_quoted(p, x) && has_tilde(p, x)) {
        c.warn(id, 2147, "Literal tilde in PATH works poorly across programs.");
    }
}

fn has_tilde(p: &Params<'_>, t: Id) -> bool {
    only_literal_string(p.ast, t).contains('~')
}

fn is_quoted(p: &Params<'_>, t: Id) -> bool {
    matches!(p.ast.get(t), Token::T_DoubleQuoted(_) | Token::T_SingleQuoted(_))
}
