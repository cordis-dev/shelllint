// SPDX-License-Identifier: GPL-3.0-or-later
// Tests for `source-functions` / `--source-functions`, `--source-from-path` and
// `--local-sources`, extensions beyond upstream ShellCheck.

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

/// Checks `main.sh` in `dir` with `-x --local-sources`.
fn run_local(dir: &Path) -> Out {
    run_in(dir, &["--norc", "-x", "--local-sources", "-f", "gcc", "main.sh"], None)
}

#[track_caller]
fn assert_refused(o: &Out) {
    assert!(o.stdout.contains("--local-sources does not allow"), "{}{}", o.stdout, o.stderr);
}

/// Makes `dir/name` a link to the folder `target`.
fn link_dir(target: &Path, dir: &Path, name: &str) {
    #[cfg(unix)]
    std::os::unix::fs::symlink(target, dir.join(name)).unwrap();
    // A junction, since Windows symlinks need extra rights.
    #[cfg(windows)]
    assert!(
        Command::new("cmd")
            .args(["/C", "mklink", "/J", name])
            .arg(target)
            .current_dir(dir)
            .stdout(Stdio::null())
            .status()
            .unwrap()
            .success()
    );
}

/// `p` without links and without the `\\?\` that Windows adds.
fn real_path(p: &Path) -> String {
    shelllint_checker::filepath::strip_verbatim(std::fs::canonicalize(p).unwrap().to_str().unwrap())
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
fn local_sources_only_follows_sources_inside_the_folder() {
    let d = TempDir::new("local");
    // Where `.git` has the short name `git~1`, `work/.git` and `work/git~1` are the same.
    for lib in ["outside/lib.sh", "work/sub/lib.sh", "work/.git/lib.sh", "work/git~1/lib.sh", "work/src/.git/lib.sh"] {
        d.write(lib, "foo=1\n");
    }
    let work = d.0.join("work");
    let check = |source: &str| {
        d.write("work/main.sh", &format!("#!/bin/bash\n. {source}\necho \"$foo\"\n"));
        run_local(&work)
    };
    for source in ["sub/lib.sh", "./sub/lib.sh"] {
        let o = check(source);
        assert_eq!(o.code, 0, "{}: {}{}", source, o.stdout, o.stderr);
    }
    for source in ["../outside/lib.sh", ".git/lib.sh", "git~1/lib.sh", "src/.git/lib.sh"] {
        let o = check(source);
        assert_eq!(o.code, 1, "{}: {}{}", source, o.stdout, o.stderr);
        assert!(o.stdout.contains("--local-sources does not allow"), "{}: {}", source, o.stdout);
    }
}

/// `.git` gets another short name than `git~1` if that one is taken.
#[cfg(windows)]
#[test]
fn local_sources_refuses_every_short_name_of_git() {
    let d = TempDir::new("local-git-short-name");
    d.write("..git/x", "");
    d.write(".git/lib.sh", "foo=1\n");
    let o = Command::new("cmd").args(["/C", "for %I in (.git) do @echo %~snxI"]).current_dir(&d.0).output().unwrap();
    let short = String::from_utf8_lossy(&o.stdout).trim().to_string();
    if !short.contains('~') {
        return; // This drive has no short names.
    }
    assert!(!short.eq_ignore_ascii_case("git~1"), "{}", short);
    d.write("main.sh", &format!("#!/bin/bash\n. '{short}/lib.sh'\necho \"$foo\"\n"));
    let followed = run_in(&d.0, &["--norc", "-x", "-f", "gcc", "main.sh"], None);
    assert_eq!(followed.code, 0, "{}: {}{}", short, followed.stdout, followed.stderr);
    assert_refused(&run_local(&d.0));
}

#[test]
fn local_sources_does_not_follow_links() {
    let d = TempDir::new("local-link");
    d.write("outside/lib.sh", "foo=1\n");
    d.write("work/main.sh", "#!/bin/bash\n. link/lib.sh\necho \"$foo\"\n");
    let work = d.0.join("work");
    link_dir(&d.0.join("outside"), &work, "link");
    let o = run_in(&work, &["--norc", "-x", "-f", "gcc", "main.sh"], None);
    assert_eq!(o.code, 0, "{}{}", o.stdout, o.stderr);
    let o = run_local(&work);
    assert_refused(&o);
    // The same link in an absolute path.
    let link = Path::new(&real_path(&work)).join("link").join("lib.sh");
    d.write("work/main.sh", &format!("#!/bin/bash\n. '{}'\necho \"$foo\"\n", link.display()));
    let o = run_local(&work);
    assert_refused(&o);
}

/// Windows drops the spaces and dots at the end of a path, but not inside it.
#[cfg(windows)]
#[test]
fn local_sources_does_not_follow_links_with_names_windows_changes() {
    let d = TempDir::new("local-link-name");
    d.write("outside/lib.sh", "foo=1\n");
    d.write("work/x", "");
    let work = d.0.join("work");
    // A `\\?\` path keeps the name as it is.
    let verbatim = std::fs::canonicalize(&work).unwrap();
    for name in ["link ", "link..."] {
        link_dir(&d.0.join("outside"), &work, "plain");
        std::fs::rename(verbatim.join("plain"), verbatim.join(name)).unwrap();
        d.write("work/main.sh", &format!("#!/bin/bash\n. '{name}/lib.sh'\necho \"$foo\"\n"));
        let followed = run_in(&work, &["--norc", "-x", "-f", "gcc", "main.sh"], None);
        let refused = run_local(&work);
        std::fs::remove_dir(verbatim.join(name)).unwrap();
        assert_eq!(followed.code, 0, "{:?}: {}{}", name, followed.stdout, followed.stderr);
        assert!(refused.stdout.contains("--local-sources does not allow"), "{:?}: {}", name, refused.stdout);
    }
}

#[test]
fn local_sources_follows_absolute_paths_inside_the_folder() {
    let d = TempDir::new("local-absolute");
    d.write("work/.shellcheckrc", "source-path=RCDIR/lib\n");
    d.write("work/lib/z.sh", "foo=1\n");
    d.write("work/main.sh", "#!/bin/bash\n. z.sh\necho \"$foo\"\n");
    let o = run_in(&d.0.join("work"), &["-x", "--local-sources", "-f", "gcc", "main.sh"], None);
    assert_eq!(o.code, 0, "{}{}", o.stdout, o.stderr);
    // The same rc file, but its folder is outside the current one.
    d.write("other/x", "");
    let o = run_in(&d.0.join("other"), &["-x", "--local-sources", "-f", "gcc", "../work/main.sh"], None);
    assert_eq!(o.code, 1, "{}{}", o.stdout, o.stderr);
    assert!(o.stdout.contains("SC1091"), "{}{}", o.stdout, o.stderr);
}

#[test]
fn local_sources_allows_inputs_spelled_differently() {
    let d = TempDir::new("local-spelling");
    d.write("outside/lib.sh", "#!/bin/bash\nexport foo=1\n");
    d.write("work/main.sh", "#!/bin/bash\n. ./../outside/lib.sh\necho \"$foo\"\n");
    let args = ["--norc", "--local-sources", "-f", "gcc", "main.sh", "../outside/lib.sh"];
    let o = run_in(&d.0.join("work"), &args, None);
    assert_eq!(o.code, 0, "{}{}", o.stdout, o.stderr);
}

/// The rc file's folder is canonical, but the inputs are given through a link.
#[test]
fn local_sources_allows_inputs_given_through_a_link() {
    let d = TempDir::new("local-input-link");
    d.write("real/.shellcheckrc", "source-path=RCDIR/lib\n");
    d.write("real/lib/z.sh", "#!/bin/bash\nexport foo=1\n");
    d.write("real/main.sh", "#!/bin/bash\n. z.sh\necho \"$foo\"\n");
    d.write("work/x", "");
    link_dir(&d.0.join("real"), &d.0, "j");
    let args = ["--local-sources", "-f", "gcc", "../j/main.sh", "../j/lib/z.sh"];
    let o = run_in(&d.0.join("work"), &args, None);
    assert_eq!(o.code, 0, "{}{}", o.stdout, o.stderr);
}

/// SCRIPTDIR is spelled like the input file, here with the short name of a folder above
/// the current one.
#[cfg(windows)]
#[test]
fn local_sources_allows_inputs_given_with_a_short_name() {
    let d = TempDir::new("local-short-name");
    d.write("long folder name/outside/lib.sh", "foo=1\n");
    d.write("long folder name/work/lib/z.sh", "foo=1\n");
    let long = d.0.join("long folder name");
    let o = Command::new("cmd").args(["/C", "for %I in (.) do @echo %~snxI"]).current_dir(&long).output().unwrap();
    let short = String::from_utf8_lossy(&o.stdout).trim().to_string();
    if !short.contains('~') {
        return; // This drive has no short names.
    }
    let work = d.0.join(short).join("work");
    let input = work.join("main.sh");
    let args = ["--norc", "-x", "--local-sources", "-f", "gcc", input.to_str().unwrap()];
    let check = |source: &str| {
        let script = format!("#!/bin/bash\n# shellcheck source-path=SCRIPTDIR/lib\n. '{source}'\necho \"$foo\"\n");
        d.write("long folder name/work/main.sh", &script);
        run_in(&long.join("work"), &args, None)
    };
    let o = check("z.sh");
    assert_eq!(o.code, 0, "{}{}", o.stdout, o.stderr);
    // Links and folders outside are still refused.
    link_dir(&long.join("outside"), &long.join("work"), "link");
    for source in ["link/lib.sh", "../outside/lib.sh"] {
        assert_refused(&check(work.join(source).to_str().unwrap()));
    }
}

#[cfg(windows)]
#[test]
fn local_sources_ignores_letter_case_on_windows() {
    let d = TempDir::new("local-case");
    d.write("outside/lib.sh", "#!/bin/bash\nexport foo=1\n");
    d.write("work/lib/in.sh", "foo=1\n");
    d.write("work/main.sh", "#!/bin/bash\n. ../outside/lib.sh\necho \"$foo\"\n");
    let work = d.0.join("work");
    let o = run_in(&work, &["--norc", "--local-sources", "-f", "gcc", "main.sh", "../Outside/LIB.sh"], None);
    assert_eq!(o.code, 0, "{}{}", o.stdout, o.stderr);

    // Out of the current folder and back in.
    d.write(
        "work/main.sh",
        "#!/bin/bash
. ../WORK/lib/in.sh
echo \"$foo\"
",
    );
    let o = run_local(&work);
    assert_eq!(o.code, 0, "{}{}", o.stdout, o.stderr);
    // The link checks still apply.
    link_dir(&d.0.join("outside"), &work, "link");
    d.write(
        "work/main.sh",
        "#!/bin/bash
. ../WORK/link/lib.sh
echo \"$foo\"
",
    );
    let o = run_local(&work);
    assert_refused(&o);

    let upper = real_path(&work).to_ascii_uppercase();
    d.write("work/main.sh", &format!("#!/bin/bash\n. '{upper}\\lib\\in.sh'\necho \"$foo\"\n"));
    let o = run_local(&work);
    assert_eq!(o.code, 0, "{}{}", o.stdout, o.stderr);
    // Another folder whose name only starts the same.
    d.write("workshop/in.sh", "foo=1\n");
    d.write("work/main.sh", &format!("#!/bin/bash\n. '{upper}SHOP\\in.sh'\necho \"$foo\"\n"));
    let o = run_local(&work);
    assert_refused(&o);
}

/// Windows ignores the case of `ö` too, not only of ASCII letters.
#[cfg(windows)]
#[test]
fn local_sources_ignores_the_case_of_other_letters_on_windows() {
    let d = TempDir::new("local-case-other");
    d.write("outside/lib.sh", "foo=1\n");
    d.write("wörk/lib/in.sh", "foo=1\n");
    let work = d.0.join("wörk");
    d.write("wörk/main.sh", "#!/bin/bash\n. '../WÖRK/lib/in.sh'\necho \"$foo\"\n");
    let o = run_local(&work);
    assert_eq!(o.code, 0, "{}{}", o.stdout, o.stderr);
    // The link checks still apply.
    link_dir(&d.0.join("outside"), &work, "link");
    d.write("wörk/main.sh", "#!/bin/bash\n. '../WÖRK/link/lib.sh'\necho \"$foo\"\n");
    assert_refused(&run_local(&work));
}

/// The script spells an input in other letter case, but reaches it through the same link.
#[cfg(windows)]
#[test]
fn local_sources_allows_inputs_in_other_case_through_the_same_link() {
    let d = TempDir::new("local-case-link");
    d.write("real/lib.sh", "#!/bin/bash\nexport foo=1\n");
    d.write("work/x", "");
    link_dir(&d.0.join("real"), &d.0, "j");
    let check = |source: &str| {
        d.write("real/main.sh", &format!("#!/bin/bash\n. {source}\necho \"$foo\"\n"));
        let args = ["--norc", "--local-sources", "-f", "gcc", "../j/main.sh", "../j/lib.sh"];
        run_in(&d.0.join("work"), &args, None)
    };
    let o = check("../j/LIB.sh");
    assert_eq!(o.code, 0, "{}{}", o.stdout, o.stderr);
    // In a case-sensitive folder, `J` could be another link.
    assert_refused(&check("../J/lib.sh"));
}

/// The current folder is a link here, so `..` leads to different places from its real
/// path and from the link.
#[test]
fn local_sources_resolves_parent_dirs_in_the_path_as_written() {
    let d = TempDir::new("local-parent");
    d.write("deep/j/lib.sh", "foo=1\n");
    d.write("deep/work/lib.sh", "foo=1\n");
    link_dir(&d.0.join("deep").join("work"), &d.0, "j");
    let real = Path::new(&real_path(&d.0)).join("deep").join("work").join("..").join("j").join("lib.sh");
    d.write("deep/work/main.sh", &format!("#!/bin/bash\n. '{}'\necho \"$foo\"\n", real.display()));
    let o = run_local(&d.0.join("j"));
    assert_refused(&o);
}

/// `-` is standard input, even if there is a file or link with that name.
#[test]
fn dash_is_not_looked_up_on_disk() {
    let d = TempDir::new("dash-link");
    d.write("away/.shellcheckrc", "disable=SC2086\n");
    d.write("away/sub/x", "");
    d.write("work/x", "");
    let work = d.0.join("work");
    link_dir(&d.0.join("away").join("sub"), &work, "-");
    let o = run_in(&work, &["--verbose", "--local-sources", "-"], None);
    assert!(o.stderr.contains("using rcfile none"), "{}{}", o.stdout, o.stderr);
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
fn local_sources_does_not_source_standard_input() {
    let d = TempDir::new("local-dash");
    d.write("main.sh", "#!/bin/bash\n. -\n");
    let o = run_local(&d.0);
    assert_refused(&o);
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
fn local_sources_shows_config_lines_but_does_not_source_them() {
    let d = TempDir::new("local-config");
    d.write(".shellcheckrc", "foo bar baz\n");
    d.write("work/main.sh", "#!/bin/bash\necho hi\n");
    let work = d.0.join("work");
    let o = run_in(&work, &["-x", "--local-sources", "main.sh"], None);
    assert!(o.stdout.contains("\nfoo bar baz\n"), "{}{}", o.stdout, o.stderr);
    // A valid config file, sourced by the same absolute name the formatter may read.
    d.write(".shellcheckrc", "disable=SC2086\n");
    let rc = real_path(&d.0.join(".shellcheckrc"));
    d.write("work/main.sh", &format!("#!/bin/bash\n. '{rc}'\n"));
    let o = run_in(&work, &["-x", "--local-sources", "-f", "gcc", "main.sh"], None);
    assert_refused(&o);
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

/// A link in the current folder could lead to a network server.
#[test]
fn local_sources_skips_relative_path_entries() {
    let d = TempDir::new("local-relative-path");
    d.write("outside/localtool", "");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(d.0.join("outside/localtool"), std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    d.write("work/main.sh", "#!/bin/bash\n# shellcheck enable=undefined-command\nlocaltool\n");
    let work = d.0.join("work");
    link_dir(&d.0.join("outside"), &work, "bin");
    let outside = d.0.join("outside");
    for (path, option, code) in [
        (Path::new("bin"), None, 0),
        (Path::new("bin"), Some("--local-sources"), 1),
        (outside.as_path(), Some("--local-sources"), 0),
    ] {
        let mut args = vec!["--norc", "-f", "gcc", "main.sh"];
        args.extend(option);
        let o = run_in(&work, &args, Some(path));
        assert_eq!(o.code, code, "{:?} {:?}: {}{}", path, option, o.stdout, o.stderr);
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
fn local_sources_still_checks_every_input_file() {
    let d = TempDir::new("local-input");
    d.write("outside/main.sh", "#!/bin/bash\necho $1\n");
    d.write("work/x", "");
    let work = d.0.join("work");
    let absolute = d.0.join("outside").join("main.sh");
    for input in [absolute.to_str().unwrap(), "../outside/main.sh"] {
        for format in ["gcc", "diff"] {
            let o = run_in(&work, &["--norc", "--local-sources", "-f", format, input], None);
            assert_eq!(o.code, 1, "{} {}: {}{}", format, input, o.stdout, o.stderr);
            assert!(o.stdout.contains("main.sh"), "{} {}: {}", format, input, o.stdout);
        }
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
