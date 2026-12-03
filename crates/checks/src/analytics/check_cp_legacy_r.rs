// SPDX-License-Identifier: GPL-3.0-or-later
// Port of ShellCheck src/ShellCheck/Analytics.hs `checkCpLegacyR`, lines 3360-3368 (5e068a5)

use crate::support::{fix_with, replace_token};
use shelllint_core::interface::new_fix;
use shelllint_analyzer::analyzerlib::{Comments, Params, is_unqualified_command};
use shelllint_analyzer::api::{CheckEntry, CheckKind};
use shelllint_core::ast::{Id, Token};
use shelllint_core::astlib::{get_all_flags, get_literal_string, get_unquoted_literal};

pub(crate) static ENTRY: CheckEntry = CheckEntry {
    module: "Analytics.hs",
    name: "checkCpLegacyR",
    registry: "node",
    order: 66,
    optional: None,
    kind: CheckKind::Node(check_cp_legacy_r),
};

fn check_cp_legacy_r(params: &Params<'_>, t: Id, c: &mut Comments) {
    if !matches!(params.ast.get(t), Token::T_SimpleCommand(..)) {
        return;
    }
    if !is_unqualified_command(params.ast, t, "cp") {
        return;
    }
    let flags = get_all_flags(params.ast, t);
    let legacy_flag = flags.iter().find(|(_, s)| s == "r");
    if let Some(&(id, _)) = legacy_flag {
        let fixed = if params.safe_fixes {
            // DIVERGENCE: `--safe-fixes`. Upstream replaces the whole word, so `cp -rf` becomes `cp -R`.
            // A `-r` that is the argument of the word before it, as in `cp -t -r a`, or that
            // follows a file name, as in `cp src -r dst`, may be a name.
            (!may_not_be_option(params, t, id))
                .then(|| get_unquoted_literal(params.ast, id).and_then(|word| keep_other_flags(&word)))
                .flatten()
        } else {
            Some("-R".to_owned())
        };
        let fix = fixed.map_or_else(new_fix, |s| fix_with(vec![replace_token(id, params, &s)]));
        c.warn_with_fix(id, 2336, "cp -r behavior is implementation-defined", fix);
    }
}

/// `--safe-fixes`: the flag word with only its `r` changed to `R`, such as `-Rf` for `-rf`.
/// Only a plain unquoted word is rewritten: the fix writes it back unquoted, so an
/// escape would be lost (`-r\;` reads as `-r;`). `get_unquoted_literal` already refuses quotes.
fn keep_other_flags(word: &str) -> Option<String> {
    if !word.chars().all(|c| c.is_ascii_alphanumeric() || "-_.,/+=:%@".contains(c)) {
        return None;
    }
    let flags = word.strip_prefix('-').filter(|rest| !rest.starts_with('-'))?;
    // `-t DIR` and `-S SUFFIX` take the rest of the word, as in `-rtdir`.
    let (flags, arg) = flags.split_at(flags.find(['t', 'S']).unwrap_or(flags.len()));
    flags.contains('r').then(|| format!("-{}{arg}", flags.replace('r', "R")))
}

/// `--safe-fixes`: whether `flag` may not be an option to every `cp`. It may be the
/// argument of the word before it: `-t`, `-S`, a short group ending in either, or a
/// long option (or its abbreviation) without `=` that needs an argument. Or it may come
/// after a file name, where BSD `cp` (and GNU with `POSIXLY_CORRECT`) has stopped reading
/// options, as in `cp src -r dst`. A word that isn't a plain literal, such as `$opt`,
/// may be either.
fn may_not_be_option(params: &Params<'_>, cmd: Id, flag: Id) -> bool {
    let Token::T_SimpleCommand(_, words) = params.ast.get(cmd) else { return true };
    let Some(i) = words.iter().position(|&w| w == flag) else { return true };
    let mut takes_arg = false;
    for &word in words.get(1..i).unwrap_or_default() {
        if std::mem::take(&mut takes_arg) {
            continue;
        }
        let Some(w) = get_literal_string(params.ast, word) else { return true };
        if let Some(name) = w.strip_prefix("--") {
            // A bare `--` ends the options.
            if name.is_empty() {
                return true;
            }
            takes_arg = !name.contains('=')
                && ["suffix", "target-directory", "no-preserve", "sparse"].iter().any(|o| o.starts_with(name));
        } else if let Some(group) = w.strip_prefix('-').filter(|g| !g.is_empty()) {
            takes_arg = group.find(['t', 'S']).is_some_and(|at| at == group.len() - 1);
        } else {
            return true;
        }
    }
    takes_arg
}
