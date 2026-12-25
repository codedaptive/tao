# 0134. A dart include that is not a regular file fails the rule

- Date: 2026-12-25
- Decided by: Orc-Tao while Bob was away, on Coord-engines' question (#16690, #16691); the designer agreed and wrote
  the line (Orc-Tao #16694).
- Spec change: SPEC-engines-common, the "There" list under "A config cctao cannot read fails the rule". A file an
  `analysis_options.yaml` names as an `include` that is a pipe, a socket or a device, or a link to one, fails the rule.
  The why names the file and `not a regular file`. The same section's nothing-there line now names ast-grep's
  sgconfig as its exception (ADR 0104); that is wording only.

## What changes
- Before this decision, `dart/options_files.rs` `followed` gave such an include `NotAvailable`, with a why that began
  `cannot read the analysis options file <file>`, so the rule read as not available.
- Now the rule is Failed before dart runs, with the why naming the file and `not a regular file`.

## Why
- **cctao cannot tell what dart would read there.** A pipe or a device can hand dart a config, `exclude` included,
  that cctao never saw. When cctao cannot tell, it treats the file as there (ADR 0111), and a config cctao cannot read
  fails the rule (ADR 0129).
- **Failed, not not available.** dart is installed and the repository named the file. What stops the run is a config
  cctao cannot read, and ADR 0129 fails the rule for that.
- **It matches the `.gitleaksignore` row** (SPEC-engines, ADR 0097), which refuses a pipe, a socket or a device for
  the same reason.

## Not chosen
- **Treating it as absent:** the section lets only nothing being there, a folder or a dangling link pass, and an
  absent include would let dart read an exclude cctao never saw.
- **A rule for every config name at once:** whether an engine reads a pipe at its config name differs by engine, and
  no other engine's case was asked. This decides only dart's includes.
