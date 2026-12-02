# 0009. Scripted checks as built: SwiftPM's scratch path, layer folders, and the nesting rule

- Date: 2026-12-01
- Decided by: the designer, while Bob is away, for his review on his return. The engines lane built the SwiftPM
  command, the `.` parts and the nesting rule this way, and its review asked for the spec to say so (engines #4890,
  through the orchestrator, #4893). The rest are the designer's answers to the lane's questions (engines #4857,
  through the orchestrator, #4859; answered #4860).
- Spec change, in `SPEC-scripted-checks.md`:
  - swift-package runs `swift package --scratch-path <scratch>/build dump-package` in the package's folder, in place
    of `swift package dump-package --package-path <folder>`;
  - a layers folder drops its `.` parts as well as a trailing `/`, and a folder of `.` parts alone is refused as
    empty;
  - `place` keys are written plainly, as `layers` items are, and "given twice" counts the `layers` items and the
    `place` keys together, so a folder that is both is refused;
  - a folder missing on disk is no failure;
  - a layers run's files (`RuleRun.files`) are the manifests among the rule's files;
  - a `clippy::excessive_nesting` rule that sets no `max_nesting` does not share a pass that has one.

  The lines in `SPEC-engines.md` and `SPEC-engines-common.md` that restate the clippy conditions now name the third.

## Why
- **The scratch path:** run with `--package-path`, SwiftPM keeps its state in the package's `.build`, so checking a
  repository would write into it. Tao does not edit what it checks. Every other file it makes goes under the
  system's temporary folder and is removed when the run ends. The Periphery adapter already reads a manifest with
  this command, and swift-package reuses it. The answer is the same, because SwiftPM reads the manifest of the
  folder it runs in.
- **`.` parts:** folders are compared as text, so `./libs` would never match `libs`, and its packages would sit in
  no layer and go unchecked. Dropping `.` makes the two the same folder. A folder of `.` alone names the rule file's
  folder itself, and every other folder is measured from there, so such a layer could place no package. Refusing it
  before anything runs says so; accepting it would read clean.
- **`place` keys, and "given twice":** a key that is not written plainly fails the same way an item does. A folder
  that is both a `layers` item and a `place` key gives two layers at one depth, and "the deepest wins" cannot
  choose between them.
- **Missing folders:** the params are read from the rule alone, so a rule file can name a layer before its first
  package exists.
- **`RuleRun.files`:** it feeds only the savings key, and no layers run is counted (SPEC-savings, under K), so
  nothing visible depends on it. The manifests the tool is asked about are the rule's own files, as for every engine
  that is given files.
- **The nesting rule:** a pass with `max_nesting` runs every member under that threshold. Clippy turns
  `excessive_nesting` off when there is no threshold, so an `excessive_nesting` rule with none gets no findings alone.
  In such a pass it would get some. The spec's test, that a rule's findings are the same grouped as alone, rules it
  out.

## Not chosen
- **`--package-path`, as first written:** it writes `.build` into the repository.
- **Reading `.` as the rule file's folder:** packages are placed by the folders below that one, so such a layer
  would hold no package.
