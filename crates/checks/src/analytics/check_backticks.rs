// SPDX-License-Identifier: GPL-3.0-or-later
// Port of ShellCheck src/ShellCheck/Analytics.hs `checkBackticks`, lines 1860-1866 (5e068a5)

use shelllint_analyzer::analyzerlib::{Comments, Params, parents};
use shelllint_analyzer::api::{CheckEntry, CheckKind};
use shelllint_core::ast::{Id, Token};

use crate::support::{fix_unless_risky, fix_with, replace_end, replace_start};

pub(crate) static ENTRY: CheckEntry = CheckEntry {
    module: "Analytics.hs",
    name: "checkBackticks",
    registry: "node",
    order: 34,
    optional: None,
    kind: CheckKind::Node(check_backticks),
};

fn check_backticks(params: &Params<'_>, t: Id, c: &mut Comments) {
    let Token::T_Backticked(list) = params.ast.get(t) else { return };
    if list.is_empty() {
        return;
    }
    // DIVERGENCE: `--safe-fixes`. No `$(...)` fix where the rewrite would change what the
    // backticks run, nor inside other backticks, where positions are off after the
    // escapes of the outer body, so the fix would land at the wrong place.
    let risky = || {
        params.unsafe_backticks.binary_search(&t).is_ok()
            || parents(params, t)[1..].iter().any(|&a| matches!(params.ast.get(a), Token::T_Backticked(_)))
    };
    let fix = fix_unless_risky(
        params,
        risky,
        fix_with(vec![replace_start(t, params, 1, "$("), replace_end(t, params, 1, ")")]),
    );
    c.style_with_fix(t, 2006, "Use $(...) notation instead of legacy backticks `...`.", fix);
}
