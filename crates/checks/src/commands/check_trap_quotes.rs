// SPDX-License-Identifier: GPL-3.0-or-later
// Port of ShellCheck src/ShellCheck/Checks/Commands.hs `checkTrapQuotes`, lines 492-515 (5e068a5)

use shelllint_analyzer::analyzerlib::{Comments, Params};
use shelllint_analyzer::api::{CheckEntry, CheckKind, CommandName};
use shelllint_core::ast::{Id, Token};
use shelllint_analyzer::cfg_analysis::{get_incoming_state, variable_must_be_declared_readonly};
use shelllint_core::astlib::{arguments, is_variable_name, oversimplify};

pub(crate) static ENTRY: CheckEntry = CheckEntry {
    module: "Checks/Commands.hs",
    name: "checkTrapQuotes",
    registry: "command",
    order: 4,
    optional: None,
    kind: CheckKind::Command(CommandName::Exactly("trap"), check_trap_quotes),
};

fn check_trap_quotes(p: &Params<'_>, t: Id, c: &mut Comments) {
    if let Some(&x) = arguments(p.ast, t).first() {
        check_trap(p, x, c);
    }
}

fn check_trap(p: &Params<'_>, x: Id, c: &mut Comments) {
    let Token::T_NormalWord(parts) = p.ast.get(x) else { return };
    let [q] = &parts[..] else { return };
    let Token::T_DoubleQuoted(rs) = p.ast.get(*q) else { return };
    for &r in rs {
        check_expansions(p, r, c);
    }
}

fn warning(id: Id, c: &mut Comments) {
    c.warn(id, 2064, "Use single quotes, otherwise this expands now rather than when signalled.");
}

fn check_expansions(p: &Params<'_>, id: Id, c: &mut Comments) {
    match p.ast.get(id) {
        Token::T_DollarExpansion(_) | Token::T_Backticked(_) | Token::T_DollarArithmetic(_) => warning(id, c),
        &Token::T_DollarBraced(_, word) => {
            let name = oversimplify(p.ast, word).concat();
            if !(is_variable_name(&name) && is_readonly(p, id, &name)) {
                warning(id, c);
            }
        }
        _ => {}
    }
}

// A readonly variable can never change value, so it doesn't matter
// whether it's expanded now or when the trap runs.
fn is_readonly(p: &Params<'_>, id: Id, name: &str) -> bool {
    (|| {
        let cfga = p.cfg_analysis.as_deref()?;
        let state = get_incoming_state(cfga, id)?;
        variable_must_be_declared_readonly(state, name)
    })()
    .unwrap_or(false)
}
