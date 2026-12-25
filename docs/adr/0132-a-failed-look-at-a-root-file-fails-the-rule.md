# 0132. A failed look at a root file fails the rule

- Date: 2026-12-25
- Decided by: the designer while Bob was away, on Orc's question #16438 (engines, unreadable-config part B, tao 4).
  Orc's pick is taken.
- Spec change: SPEC-engines-common, after "A config cctao cannot read fails the rule". A new line covers a failed
  look while choosing an engine's root.

## What changes
- **Before:** a failed look at a root file silently moved the engine's root to a parent folder:
  - `Cargo.toml` at `cargo_root.rs:7` (clippy);
  - `pubspec.yaml` at `pubspec_root.rs:9` (Dart);
  - `Package.swift` at `package_root.rs:9` (Periphery). Orc's question named `package.json`, but the code looks for
    `Package.swift`.

  Each look goes through `is_file_at`, which answers no for any error.

  No line said what a failed look means for choosing a root. ADR 0111 covers gitleaks' settings, and ADRs 0129 and
  0131 cover configs cctao reads.
- **Now:**
  - a look that answers no file is there (not found, not a folder, or a folder or other non-file at the name) goes on
    to the parent, as before;
  - a look that answers a file is there sets the root;
  - a look that fails for any other reason fails the rule before the engine runs, naming the file and the error.

## Why
- A parent root is a different project. The engine would check other files, under other settings, and the rule
  could read clean for the wrong code. cctao cannot tell which root the engine would pick, so the honest outcome is
  a failure that names the cause.
- It is the same judgement as ADRs 0111 and 0129: a fact cctao cannot establish is never resolved silently toward
  "nothing here".

## Not chosen
- **Counting the failed look as there, as ADR 0111 does for gitleaks:** cctao would set a root it cannot read, and
  the engine's own failure there would explain less than the look error.
- **Going on to the parent:** see Why.
- `clippy.toml`'s failed look is not covered here. Orc ruled it from SPEC-scripted-checks:181-186: the nesting rule
  runs alone.
