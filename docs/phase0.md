# Phase 0: groundwork

Status as of 2026-11-06.

## Reference and oracle

- `reference/shellcheck` is a git submodule pinned to upstream commit `5e068a5`
  (2026-12-02, `v0.12.0`). Phase 0 was done at `e11f964` (`v0.11.0-171-ge11f964`);
  the counts below are from then.
- The oracle is the container image `koalaman/shellcheck:v0.12.0`, the release of
  the pinned commit, so the source we port and the binary we compare against match.

```bash
printf 'echo $foo\n' | podman run --rm -i docker.io/koalaman/shellcheck:v0.12.0 -s bash -f json1 -
```

## Test corpus (`corpus/`)

Built by `tools/extract_corpus.py`, which parses every `prop_` test in the Haskell source.

| Kind | Count | Meaning |
|---|---|---|
| `node` | 1,386 | `verify` / `verifyNot`: one per-token check fires or stays silent |
| `tree` | 377 | `verifyTree` / `verifyNotTree`: one whole-script check |
| `codes` | 27 | `verifyCodes`: exact SC codes expected |
| `parse` | 315 | `isOk` / `isWarning` / `isNotOk` on a parser function |
| `unit` | 225 | Tests of internal helpers and end-to-end `Checker.hs` tests; kept as source |
| `unparsed` | 4 | Parser tests that use combinator expressions; kept as source |

`tools/validate_corpus.py` ran every runnable script through the oracle and
recorded `oracle_codes` on each record. Of the 1,576 node/tree/codes tests
whose check has known SC codes, 1,574 (99.9%) agree with the oracle. The 2
disagreements (`checkShebang`, `checkMultipleBangs`) are listed in
`corpus/validation.json`. 214 tests target checks whose codes the static scan
could not see; the manifest fills those in from oracle results.

Bashism tests run with `-s sh`; all other scripts without a shebang run with `-s bash`.

## Task manifest (`corpus/tasks.json`)

Built by `tools/build_manifest.py` from ShellCheck's registration lists
(`nodeChecks`, `treeChecks`, `optionalChecks`, `commandChecks`, ShellSupport `checks`).

- 186 registered checks, covering 1,696 tests.
- Grouped into **160 tasks** of at most ~20 Haskell lines each (larger checks stand alone).
- 8 tasks need the control-flow/data-flow layer (`phase: "cfg"`) and wait for it.
- Every check has a known SC code list.

Correction to earlier estimates: the earlier "~275 checks" counted multi-equation
definitions more than once. The real number of registered checks is 186.

## Not done yet (Phase 1)

The Rust workspace is only a stub binary. Before fan-out we still need the AST
types, the parser, the analyzer helpers (ASTLib/AnalyzerLib), the check
registration API, the CLI, output formats, directives and `.shellcheckrc`.

## Regenerating

```bash
python3 -I tools/extract_corpus.py reference/shellcheck/src/ShellCheck corpus
python3 -I tools/validate_corpus.py corpus
python3 -I tools/build_manifest.py reference/shellcheck/src/ShellCheck corpus corpus/tasks.json
python3 -I tools/oracle_full.py corpus /path/to/linux/shellcheck   # bash, ulimit and timeout
```

On Windows, add `-X utf8` (the Haskell sources are UTF-8). `oracle_full.py`
needs a Linux shellcheck binary; one way is to copy `/bin/shellcheck` out of
the image and run the script in an Alpine container with python3 and bash.
Then refresh `corpus/parity-baseline.json` and `corpus/parity-full-baseline.json`
with `parity --update-baseline` (and `--full`) once every mismatch is explained.
