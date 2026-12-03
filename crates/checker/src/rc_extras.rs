// SPDX-License-Identifier: GPL-3.0-or-later
// Extension beyond ShellCheck: the formatter keys `color=` and
// `wiki-link-count=` in .shellcheckrc.
//
// DIVERGENCE: upstream reports both as unknown rc keys (SC1107). The CLI and
// the language server blank them out with `strip_extras` (keeping every line
// and column) before the text reaches the parser; the CLI also applies their
// values. A key with an invalid value is left in place, where the parser
// reports it as unknown.

use shelllint_core::interface::ColorOption;

/// Values `.shellcheckrc` can give for the formatter.
#[derive(Default, Debug, PartialEq, Eq)]
pub struct RcExtras {
    pub color: Option<ColorOption>,
    pub wiki_link_count: Option<i64>,
}

/// A value without one pair of matching `"` or `'` around it, as other rc keys allow.
fn unquote(v: &str) -> &str {
    ['"', '\''].iter().find_map(|&q| v.strip_prefix(q)?.strip_suffix(q)).unwrap_or(v)
}

pub fn extra_value(token: &str, extras: &mut RcExtras) -> bool {
    if let Some(v) = token.strip_prefix("color=").map(unquote) {
        let c = match v {
            "auto" => ColorOption::ColorAuto,
            "always" => ColorOption::ColorAlways,
            "never" => ColorOption::ColorNever,
            _ => return false,
        };
        extras.color = Some(c);
        true
    } else if let Some(v) = token.strip_prefix("wiki-link-count=").map(unquote) {
        if v.is_empty() || !v.chars().all(|c| c.is_ascii_digit()) {
            return false;
        }
        extras.wiki_link_count = Some(v.parse::<i64>().unwrap_or(i64::MAX));
        true
    } else {
        false
    }
}

/// The directives of an rc file as (line index, start, end, text), columns in
/// chars. Comments are skipped; a quoted value may contain whitespace.
pub fn tokens(text: &str) -> Vec<(usize, usize, usize, String)> {
    let mut out = vec![];
    for (n, line) in text.split('\n').enumerate() {
        let chars: Vec<char> = line.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            if chars[i].is_whitespace() {
                i += 1;
                continue;
            }
            if chars[i] == '#' {
                break;
            }
            let start = i;
            while i < chars.len() && !chars[i].is_whitespace() {
                if chars[i] == '=' && i + 1 < chars.len() && (chars[i + 1] == '"' || chars[i + 1] == '\'') {
                    let q = chars[i + 1];
                    i += 2;
                    while i < chars.len() && chars[i] != q {
                        i += 1;
                    }
                }
                i += 1;
            }
            let end = i.min(chars.len());
            out.push((n, start, end, chars[start..end].iter().collect()));
        }
    }
    out
}

/// Blank out the `color=` / `wiki-link-count=` directives of an rc file,
/// keeping every line and column. The text is returned unchanged when there
/// are none.
pub fn strip_extras(text: &str) -> (String, RcExtras) {
    let mut extras = RcExtras::default();
    if !text.contains("color=") && !text.contains("wiki-link-count=") {
        return (text.to_string(), extras);
    }
    let mut lines: Vec<Vec<char>> = text.split('\n').map(|l| l.chars().collect()).collect();
    for (n, start, end, token) in tokens(text) {
        if extra_value(&token, &mut extras) {
            for c in &mut lines[n][start..end] {
                *c = ' ';
            }
        }
    }
    (lines.into_iter().map(|l| l.into_iter().collect::<String>()).collect::<Vec<_>>().join("\n"), extras)
}
