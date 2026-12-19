# SPEC self-check: Tao's own rule file (2026-11-17)

Governed by: MISSION-temperare How the code is written ("carries a rule file from its first day and is checked by
itself", default) and Done 8; 13-TO-TOOLS-deep-modules.md, Temperare, rule 1 and its default for `procio`. Owner:
the orchestrator (workspace root). Needs WO-rules-8 and the ast-grep adapter.

## WO-orc-selfcheck-1
- `tao.toml` at the repository root (its head and its own rule; the baseline overrides of WO-orc-selfcheck-2 and
  SPEC-baseline sit between them):
```toml
version = 1
owner = "maintainers"
baseline = ["standard@1", "house@2"]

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
- `cctao check` on Tao itself reports nothing; a test file in another crate that names `Command::new` is reported.
- Scope since Tao plan step 2 (develop ec9844e): the rule covers this repository's code, tests included. ccvcslib
  (the workspace pin, v0.6.2 since develop d932f45) is a dependency, not a crate of this workspace, and starts git
  itself; the rule does not read it, and the docs say so (SECURITY.md "Two places start programs"). Test code asks git through ccvcslib or
  builds its own `procio::Cmd` and runs it with `procio::run`, never through `std::process::Command`. procio holds
  no test-only helpers: its public interface is what the product's code calls.

## WO-orc-selfcheck-2: the register-citation check (Tao plan step 4.4; SPEC-baseline house@2)
- `tao.toml` takes house@2 beside standard@1: `baseline = ["standard@1", "house@2"]`. It could take it only once
  the installed binary that tool-check runs at every landing knew house@2 (the old `tm` 0.4.0 did not, and a rule
  file taking it would have exited 2 there), so it took it once tool-check ran the installed `cctao` 0.5.0
  (SPEC-rename, Order).
- Its three citation rules (`tm-house-no-register-citation-rust`, `-swift`, `-python`) each take an `[[override]]`
  with `exclude = ["crates/rules/baseline/**"]`, as the standard@1 rules do: the sets' cases break their rules on
  purpose.
- Each of house@2's other 36 rules takes an `[[override]]` with `off = true`. Step 4 brings in the citation check
  alone; whether Tao takes the rest of the house set is a separate question, held for Bob.
- `cctao check` on Tao itself still reports nothing: the citation rules are `only_with_base`, so a plain check
  lists them as not applicable. Under `--base`, as tool-check runs it at each landing, a comment the change adds that
  cites a register number is a warning, which holds nothing.
