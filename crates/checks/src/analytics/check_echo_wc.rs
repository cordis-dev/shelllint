// SPDX-License-Identifier: GPL-3.0-or-later
// Port of ShellCheck src/ShellCheck/Analytics.hs `checkEchoWc`, lines 467-478 (5e068a5)

use shelllint_analyzer::analyzerlib::{Comments, Params};
use shelllint_analyzer::api::{CheckEntry, CheckKind};
use shelllint_core::ast::{Id, Token};
use shelllint_core::astlib::oversimplify;

pub(crate) static ENTRY: CheckEntry = CheckEntry {
    module: "Analytics.hs",
    name: "checkEchoWc",
    registry: "node",
    order: 21,
    optional: None,
    kind: CheckKind::Node(check_echo_wc),
};

fn check_echo_wc(p: &Params<'_>, t: Id, c: &mut Comments) {
    let Token::T_Pipeline(_, cmds) = p.ast.get(t) else { return };
    let &[a, b] = &cmds[..] else { return };
    let acmd = oversimplify(p.ast, a);
    let bcmd = oversimplify(p.ast, b);
    let count_msg = |c: &mut Comments| c.style(t, 2000, "See if you can use ${#variable} instead.");
    if acmd == ["echo", "${VAR}"] {
        match &bcmd[..] {
            [x, y] if x == "wc" && y == "-c" => count_msg(c),
            [x, y] if x == "wc" && y == "-m" => count_msg(c),
            _ => {}
        }
    }
}
