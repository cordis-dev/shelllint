// SPDX-License-Identifier: GPL-3.0-or-later
// Port of ShellCheck src/ShellCheck/Analytics.hs `checkSshHereDoc`, lines 2093-2104 (5e068a5)

use shelllint_analyzer::analyzerlib::{Comments, Params, is_command};
use shelllint_analyzer::api::{CheckEntry, CheckKind};
use shelllint_core::ast::{Id, Quoted, Token};
use shelllint_core::astlib::{e4m, is_constant};

pub(crate) static ENTRY: CheckEntry = CheckEntry {
    module: "Analytics.hs",
    name: "checkSshHereDoc",
    registry: "node",
    order: 41,
    optional: None,
    kind: CheckKind::Node(check_ssh_here_doc),
};

fn check_ssh_here_doc(p: &Params<'_>, t: Id, c: &mut Comments) {
    let Token::T_Redirecting(redirs, cmd) = p.ast.get(t) else { return };
    if is_command(p.ast, *cmd, "ssh") {
        for &r in redirs {
            check_here_doc(p, r, c);
        }
    }
}

fn check_here_doc(p: &Params<'_>, r: Id, c: &mut Comments) {
    let Token::T_FdRedirect(_, hd) = p.ast.get(r) else { return };
    let Token::T_HereDoc(_, Quoted::Unquoted, token, tokens) = p.ast.get(*hd) else { return };
    if !tokens.iter().all(|&x| is_constant(p.ast, x)) {
        c.warn(
            *hd,
            2087,
            format!(
                "Quote '{}' to make here document expansions happen on the server side rather than on the client.",
                e4m(token)
            ),
        );
    }
}
