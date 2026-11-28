# SPEC self-check: Temperare's own rule file (Designer-Temperare, 2026-11-17)

Governed by: MISSION-temperare How the code is written ("carries a rule file from its first day and is checked by
itself", default) and Done 8; 13-TO-TOOLS-deep-modules.md, Temperare, rule 1 and its default for `procio`. Owner:
the orchestrator (workspace root). Needs WO-rules-8 and the ast-grep adapter.

## WO-orc-selfcheck-1
- `temperare.toml` at the repository root:
```toml
version = 1
owner = "orc"

[kits.procio]
paths = ["crates/procio/**"]
owner = "procio"

[[rule]]
id = "programs-run-only-in-procio"
engine = "ast-grep"
check = "rules/programs-run-only-in-procio.yml"
paths = ["crates/**/*.rs"]
outside_kits = ["procio"]
severity = "error"
fix = "Run other programs through procio (procio::run, procio::Cmd); only procio starts a process."
```
- `rules/programs-run-only-in-procio.yml`: ast-grep, language Rust, matching `std::process::Command`,
  `process::Command` and `Command::new` (a use or a call).
- `tm check` on Temperare itself reports nothing; a test file in another crate that names `Command::new` is reported.
- Scope since Tao plan step 2 (S-26 record updated, develop ec9844e): the rule covers this repository's code, tests
  included. ccvcslib (v0.2.0 since develop da51f04) is a dependency, not a crate of this workspace, and starts git itself; the rule does not
  read it, and the docs say so (SECURITY.md "Two places start programs"). Test code asks git through ccvcslib or
  through procio's fixture helpers (G1c), never through `std::process::Command`.

## WO-orc-selfcheck-2: the register-citation check (Tao plan step 4.4; SPEC-baseline house@2; Orc #3951 (C))
- Once the installed `tm` carries house@2, `temperare.toml` takes it beside standard@1: `baseline = ["standard@1",
  "house@2"]`. house@2 on develop is not enough: tool-check runs the installed `~/.local/bin/tm` at every landing
  (0.4.0 today), which does not know house@2, so a rule file taking it would exit 2 there (Orc #4024). That is the
  same condition as codeteam-jj's file (SPEC-baseline, Who takes it): the release of Tao plan step 5.
- With the rename (SPEC-rename, Order; Orc #4165): the file is `tao.toml` by then, and it takes house@2 in the first
  orc landing whose tool-check runs the installed `cctao`, the last move of the release sitting.
- Its three citation rules (`tm-house-no-register-citation-rust`, `-swift`, `-python`) each take an `[[override]]`
  with `exclude = ["crates/rules/baseline/**"]`, as the standard@1 rules do: the sets' cases break their rules on
  purpose.
- Each of house@2's other 36 rules takes an `[[override]]` with `off = true`. Step 4 brings in the citation check
  alone; whether temperare takes the rest of the house set is a separate question (next review).
- `tm check` on Temperare itself still reports nothing: the citation rules are `only_with_base`, so a plain check
  lists them as not applicable. Under `--base`, as tool-check runs it at each landing, a comment the change adds that
  cites a register number is a warning, which holds nothing.
