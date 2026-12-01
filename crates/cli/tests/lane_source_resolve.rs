// SPDX-License-Identifier: GPL-3.0-or-later
// Tests for `source-functions` / `--source-functions` and `--source-from-path`,
// extensions beyond upstream ShellCheck.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

struct Out {
    code: i32,
    stdout: String,
    stderr: String,
}

/// A scratch directory, removed on drop.
struct TempDir(PathBuf);

impl TempDir {
    fn new(name: &str) -> Self {
        let d = std::env::temp_dir().join(format!("shelllint-srcres-{}-{}", std::process::id(), name));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        TempDir(d)
    }
    fn write(&self, name: &str, contents: &str) {
        let p = self.0.join(name);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, contents).unwrap();
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The program in `dir`, without the options and config files of the user running the tests.
fn command(dir: &Path, args: &[&str]) -> Command {
    let none = dir.join("nohome");
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_shelllint"));
    cmd.args(args).current_dir(dir).env_remove("SHELLCHECK_OPTS").stdin(Stdio::null());
    cmd.env("HOME", &none).env("APPDATA", &none).env("XDG_CONFIG_HOME", &none);
    cmd
}

fn output(cmd: &mut Command) -> Out {
    let o = cmd.output().unwrap();
    Out {
        code: o.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&o.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&o.stderr).into_owned(),
    }
}

fn run_in(dir: &Path, args: &[&str], path: Option<&Path>) -> Out {
    let mut cmd = command(dir, args);
    if let Some(p) = path {
        cmd.env("PATH", p);
    }
    output(&mut cmd)
}

const WRAPPER: &str = "#!/bin/bash\nload lib.sh\necho \"$foo\"\n";

fn wrapper_dir(name: &str) -> TempDir {
    let d = TempDir::new(name);
    d.write("lib.sh", "foo=1\n");
    d.write("main.sh", WRAPPER);
    d
}

#[test]
fn wrapper_call_is_not_followed_by_default() {
    let d = wrapper_dir("default");
    let o = run_in(&d.0, &["-x", "-f", "gcc", "main.sh"], None);
    assert_eq!(o.code, 1, "{}{}", o.stdout, o.stderr);
    assert!(o.stdout.contains("SC2154"), "{}", o.stdout);
}

#[test]
fn source_functions_flag_follows_wrapper() {
    let d = wrapper_dir("flag");
    let o = run_in(&d.0, &["-x", "--source-functions=load", "-f", "gcc", "main.sh"], None);
    assert_eq!(o.code, 0, "{}{}", o.stdout, o.stderr);
    assert_eq!(o.stdout, "");
    // A list of names; the other name does not matter.
    let o = run_in(&d.0, &["-x", "--source-functions=use,load", "-f", "gcc", "main.sh"], None);
    assert_eq!(o.code, 0, "{}{}", o.stdout, o.stderr);
    // A different name does not follow `load`.
    let o = run_in(&d.0, &["-x", "--source-functions=use", "-f", "gcc", "main.sh"], None);
    assert_eq!(o.code, 1, "{}{}", o.stdout, o.stderr);
}

#[test]
fn source_functions_in_rc_follows_wrapper() {
    let d = wrapper_dir("rc");
    d.write(".shellcheckrc", "source-functions=load,use\nexternal-sources=true\n");
    let o = run_in(&d.0, &["-f", "gcc", "main.sh"], None);
    assert_eq!(o.code, 0, "{}{}", o.stdout, o.stderr);
    assert_eq!(o.stdout, "");
    // --norc turns it off again.
    let o = run_in(&d.0, &["--norc", "-x", "-f", "gcc", "main.sh"], None);
    assert_eq!(o.code, 1, "{}{}", o.stdout, o.stderr);
}

#[test]
fn source_functions_reports_missing_file_and_ignores_dynamic_args() {
    let d = TempDir::new("missing");
    d.write("main.sh", "#!/bin/bash\nload nothere.sh\nload \"$x\"\nload\n");
    let o = run_in(&d.0, &["-x", "--source-functions=load", "-f", "gcc", "main.sh"], None);
    assert!(o.stdout.contains("SC1091"), "{}", o.stdout);
    // Non-literal and missing arguments are left alone: no SC1090.
    assert!(!o.stdout.contains("SC1090"), "{}", o.stdout);
    // Without the option nothing is said about the wrapper.
    let o = run_in(&d.0, &["-x", "-f", "gcc", "main.sh"], None);
    assert!(!o.stdout.contains("SC1091"), "{}", o.stdout);
}

#[test]
fn source_from_path_finds_bare_filename_on_path() {
    let d = TempDir::new("frompath");
    d.write("bin/lib.sh", "foo=1\n");
    d.write("work/main.sh", "#!/bin/bash\nsource lib.sh\necho \"$foo\"\n");
    let bin = d.0.join("bin");
    let work = d.0.join("work");
    // Default: $PATH is not searched.
    let o = run_in(&work, &["-x", "-f", "gcc", "main.sh"], Some(&bin));
    assert_eq!(o.code, 1, "{}{}", o.stdout, o.stderr);
    assert!(o.stdout.contains("SC1091"), "{}", o.stdout);
    assert!(o.stdout.contains("SC2154"), "{}", o.stdout);
    // With the flag it is found.
    let o = run_in(&work, &["-x", "--source-from-path", "-f", "gcc", "main.sh"], Some(&bin));
    assert_eq!(o.code, 0, "{}{}", o.stdout, o.stderr);
    assert_eq!(o.stdout, "");
}

#[test]
fn source_from_path_only_for_bare_names_and_after_normal_search() {
    let d = TempDir::new("bare");
    d.write("bin/lib.sh", "foo=1\n");
    d.write("work/main.sh", "#!/bin/bash\nsource sub/lib.sh\necho \"$foo\"\n");
    let bin = d.0.join("bin");
    let work = d.0.join("work");
    let o = run_in(&work, &["-x", "--source-from-path", "-f", "gcc", "main.sh"], Some(&bin));
    assert_eq!(o.code, 1, "{}{}", o.stdout, o.stderr);
    assert!(o.stdout.contains("SC1091"), "{}", o.stdout);
    // A copy next to the script wins over $PATH.
    d.write("work/lib.sh", "bar=1\n");
    d.write("work/main2.sh", "#!/bin/bash\nsource lib.sh\necho \"$foo\" \"$bar\"\n");
    let o = run_in(&work, &["-x", "--source-from-path", "-f", "gcc", "main2.sh"], Some(&bin));
    assert!(o.stdout.contains("foo is referenced but not assigned"), "{}", o.stdout);
    assert!(!o.stdout.contains("bar is referenced"), "{}", o.stdout);
}

#[test]
fn folder_called_dash_still_finds_editorconfig() {
    let d = TempDir::new("dash-folder");
    d.write(
        ".editorconfig",
        "[*]
shellcheck.disable=SC2086
",
    );
    d.write(
        "work/-/main.sh",
        "#!/bin/sh
echo $1
",
    );
    let o = run_in(&d.0.join("work"), &["-f", "gcc", "--", "-/main.sh"], None);
    assert_eq!(o.code, 0, "{}{}", o.stdout, o.stderr);
}

#[test]
fn cache_depends_on_the_home_directory() {
    let d = TempDir::new("cache-home");
    d.write("h1/lib/l.sh", "foo=1\n");
    d.write("h2/lib/l.sh", "bar=1\n");
    d.write("main.sh", "#!/bin/bash\n# shellcheck source-path=~/lib\n. l.sh\necho \"$foo\"\n");
    for (home, code) in [("h1", 0), ("h2", 1), ("h1", 0)] {
        let mut cmd = command(&d.0, &["--norc", "-x", "--cache-dir=c", "-f", "gcc", "main.sh"]);
        let o = output(cmd.env(if cfg!(windows) { "USERPROFILE" } else { "HOME" }, d.0.join(home)));
        assert_eq!(o.code, code, "{}: {}{}", home, o.stdout, o.stderr);
    }
}

#[test]
fn cache_tells_an_empty_path_from_an_unset_one() {
    let d = TempDir::new("cache-path");
    d.write("main.sh", "#!/bin/bash\nnosuchtool_a\n");
    for (path, code) in [(None, 0), (Some(""), 1), (None, 0)] {
        let mut cmd = command(&d.0, &["--norc", "--enable=undefined-command", "--cache-dir=c", "-f", "gcc", "main.sh"]);
        cmd.env_remove("PATH");
        if let Some(p) = path {
            cmd.env("PATH", p);
        }
        let o = output(&mut cmd);
        assert_eq!(o.code, code, "{:?}: {}{}", path, o.stdout, o.stderr);
    }
}

/// `undefined-command` looks up relative `$PATH` entries from the current folder.
#[test]
fn cache_depends_on_the_current_folder_if_path_does() {
    let d = TempDir::new("cache-relative-path");
    for dir in ["a", "b"] {
        d.write(
            &format!("{dir}/main.sh"),
            "#!/bin/bash
localtool
",
        );
    }
    d.write("a/bin/localtool", "");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(d.0.join("a/bin/localtool"), std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    for (dir, code) in [("a", 0), ("b", 1), ("a", 0)] {
        let args = ["--norc", "--enable=undefined-command", "--cache-dir=../c", "-f", "gcc", "main.sh"];
        let o = run_in(&d.0.join(dir), &args, Some(Path::new("bin")));
        assert_eq!(o.code, code, "{}: {}{}", dir, o.stdout, o.stderr);
    }
}

#[test]
fn source_functions_flag_works_with_the_cache() {
    let d = wrapper_dir("cache");
    for _ in 0..2 {
        let args = ["--norc", "-x", "--source-functions=load", "--cache-dir=c", "-f", "gcc", "main.sh"];
        let o = run_in(&d.0, &args, None);
        assert_eq!(o.code, 0, "{}{}", o.stdout, o.stderr);
    }
}

#[test]
fn sourced_function_no_sc2119() {
    let d = TempDir::new("sc2119-sourced");
    d.write("lib.sh", "f() { echo \"f $*\"; }\n");
    d.write("test.sh", "#!/bin/sh\n. ./lib.sh\nf\n");
    let o = run_in(&d.0, &["-x", "test.sh"], None);
    assert!(!o.stdout.contains("SC2119") && !o.stdout.contains("SC2120"), "{}", o.stdout);
}

#[test]
fn same_file_function_keeps_sc2119_sc2120() {
    let d = TempDir::new("sc2119-same");
    d.write("test.sh", "#!/bin/sh\nf() { echo \"$1\"; }\nf\n");
    let o = run_in(&d.0, &["test.sh"], None);
    assert!(o.stdout.contains("line 3") && o.stdout.contains("SC2119"), "{}", o.stdout);
    assert!(o.stdout.contains("line 2") && o.stdout.contains("SC2120"), "{}", o.stdout);
}
