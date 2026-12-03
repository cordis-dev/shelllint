// SPDX-License-Identifier: GPL-3.0-or-later
// Port of ShellCheck src/ShellCheck/Formatter/JSON1.hs (5e068a5)
//
// DIVERGENCE: see json.rs; the shared comment/fix encoders live there since
// the Haskell instances are textually identical.

use std::io::Write;

use shelllint_core::interface::{CheckResult, PositionedComment, SystemInterface};

use crate::json::comments_json;
use crate::*;

pub struct Json1 {
    list: Vec<PositionedComment>,
}

pub fn format() -> Json1 {
    Json1 { list: vec![] }
}

impl Formatter for Json1 {
    fn header(&mut self, _out: &mut dyn Write) {}

    fn on_failure(&mut self, file: &str, msg: &str, _out: &mut dyn Write) {
        eprintln!("{}: {}", file, msg);
    }

    fn on_result(&mut self, cr: &CheckResult, sys: &dyn SystemInterface, _out: &mut dyn Write) {
        for group in group_with(&cr.comments, |c| source_file(c).to_string()) {
            let contents = read_or_empty(sys, source_file(&group[0]));
            let mut new = make_non_virtual(group, &contents);
            new.append(&mut self.list);
            self.list = new;
        }
    }

    fn footer(&mut self, out: &mut dyn Write) {
        let mut s = String::from("{\"comments\":");
        comments_json(&self.list, &mut s);
        s.push('}');
        let _ = writeln!(out, "{}", s);
    }
}
