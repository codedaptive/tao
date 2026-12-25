# SPEC scripted checks: layers, co-change, clippy in one pass (2026-12-01)

Governed by milestone tao 9 (Bob, 2026-12-01, through creator). codeteam is moving its built-in landing checks into
the tools that own them, and three of those checks are cctao's:
1. the layer direction read from build manifests;
2. a change that must touch a second set of files (a public surface and its doc);
3. every clippy rule in one `cargo clippy` pass.

The why, and what was not chosen, is in ADR 0008. ADR 0009 records the changes made once the engines were built.

Lanes:
- rules: two `Engine` variants;
- engines: two adapters, the git entry's second check, and the clippy pass;
- report: the base filter keeps a git rule's findings, and a finding with no line whose file is new or has an added
  line;
- cli: the make accept cases;
- orc: the docs.

It lands as one batch, then v0.6.0 is released.

## WO-engines-layers: the layer direction (engines; rules for the variants)
- **What it answers:** no package in a lower layer depends, by path, on a package in a higher layer. It replaces
  codeteam's `layer_violations`, which read the manifests' text itself.
- **Two engines, one check each, `layers`:**
  - `cargo-metadata` (`Engine::CargoMetadata`) reads Cargo.toml.
  - `swift-package` (`Engine::SwiftPackage`) reads Package.swift.
  - Any other check is Failed before anything runs, with the why `<engine> has one check, layers`, the same way git
    refuses any check it does not have.
  - A repository holding both languages writes two rules, one per engine, with the same params.
- **Tao parses no manifest.** The path dependencies come from the build tool's own answer:
  - **cargo-metadata:** `cargo metadata --no-deps --format-version 1 --offline --manifest-path <Cargo.toml>` runs in
    the rule file's folder, once for each Cargo.toml in the rule's files that no earlier answer covered. A
    workspace's answer covers every member. Each entry of a package's `dependencies` that carries `path` is a path
    dependency, of every `kind` (normal, dev, build) and for every `target`. A Cargo.toml with no `[package]` (a
    virtual workspace) gives no package itself.
  - **swift-package:** `swift package --scratch-path <scratch>/build dump-package` runs in the package's folder, once
    for each Package.swift in the rule's files. `<scratch>` is a new folder Tao makes under the system's temporary
    folder for the rule's run and removes when the run ends, so SwiftPM writes nothing in the package's `.build`.
    The Periphery adapter reads a manifest with the same command. Each entry of `dependencies` that is a
    `fileSystem` entry (`local` in older Swift) is a path dependency, at its `path`. Swift runs the manifest to
    answer, as `swift build` does; dump-package resolves no dependency, so nothing is fetched. SECURITY.md says so.
  - Both tools print each path as an absolute path. Seen on cargo 1.95 and Swift 6.4.2, with `kind` `dev` for a
    dev-dependency. The lane captures each tool's real output once as fixtures and names the versions.
- **When it does not run:**
  - **No manifest:** a rule none of whose files is a Cargo.toml (a Package.swift for swift-package) settles as "no
    file its engine checks", before availability, as ShellCheck's does.
  - **No tool:** cargo-metadata needs `cargo` and swift-package needs `swift`. Without the tool the rule is
    NotAvailable, with its own exit code, never clean.
  - **No answer:** a tool that exits non-zero, or prints output the reader cannot read, makes the rule Failed with
    its stderr, never clean.
- **The params:**
  - `layers` (required): the layer folders, lowest first, a non-empty list. Each is a folder relative to the rule
    file's folder, written plainly: no glob character, no `..` part, no empty part, not absolute. A trailing `/` and
    every `.` part are dropped, so `./libs/` is `libs`. A folder of `.` parts alone (`.`, `./`) is then empty, and so
    is not written plainly.
  - `place` (optional): a table from a folder to one of the `layers` items. Each key is written plainly, as a
    `layers` item is. The folder and everything under it sit in that layer, whatever folder holds them. moot's is
    `place = { "packages/libs/LatticeLib/rust-providers" = "packages/kits" }`.
  - The params are read from the rule alone. A `layers` item or `place` key with no folder on disk is no failure: it
    holds no package.
  - These make the rule Failed before anything runs, naming the param and the item:
    - `layers` missing;
    - a folder not written plainly;
    - a folder given twice, counting the `layers` items and the `place` keys together, compared once the trailing
      `/` and the `.` parts are dropped. So a folder that is both a `layers` item and a `place` key is given twice;
    - a `place` value that is not a `layers` item;
    - any other param.
- **A package's layer:** take the folder that holds its manifest, canonical. Find the deepest of the `layers` items
  and `place` keys that is that folder or holds it. A `layers` item gives its own layer; a `place` key gives its
  value's layer. A package under none of them is in no layer, and is neither checked nor checked against.
- **A dependency's layer:** the same, for the folder its path names, canonical. A folder outside the rule file's
  folder is in no layer.
- **A finding:** each path dependency from a package to a package in a later layer of `layers`. A dependency in the
  same layer, a lower one, or no layer is not a finding.
  - **Path:** the depending package's manifest, relative to the rule file's folder.
  - **Line:** none. The tool's answer gives none, so text output prints the path alone. Under `--base` the finding
    is new when the base's run gives none with the same manifest and `what` (the comparison, SPEC-report
    WO-report-3); under `--added-lines`, when the manifest has an added line or is new since the base
    (SPEC-engines-common, a finding with no line under `--base`).
  - **What:** `<package folder> (layer <layer>) depends on <dependency folder> (layer <layer>), a higher layer`,
    with each folder relative to the rule file's folder.
  - **Exception:** one finding is silenced as any other: `path` is the manifest, and `what` names the dependency
    folder.
- **Runs and counts:** each rule runs alone, since `shares_with` has no arm for either engine. No check run is
  counted for tokens saved, as SPEC-savings says under K: no agent reads the tools' JSON, so counting it would
  inflate the savings. A run's files (`RuleRun.files`, which feed only the savings key) are the manifests among the
  rule's files, the ones the tool is asked about. The path-dependency manifests the tool also reads are not listed.
- **Version:**
  - cargo-metadata: the first version word of `cargo --version`.
  - swift-package: the word after `Swift version` in `swift --version`, which is Swift's own version. On macOS the
    line opens with the driver's version (`swift-driver version: 1.168.6 Apple Swift version 6.4.2 ...`), so the
    first version word would be the driver's. On Linux the line opens with `Swift version`. Output with no
    `Swift version` gives an unknown version, as for any engine whose version cannot be read.
- An example, moot's layers for Rust:

```toml
[[rule]]
id = "layers-rust"
engine = "cargo-metadata"
check = "layers"
severity = "error"
fix = "Depend only on packages in your own layer or below: move the shared code down, or place the package in its real layer."
params = { layers = ["packages/libs", "packages/kits", "packages/apple", "apps"], place = { "packages/libs/LatticeLib/rust-providers" = "packages/kits" } }
```

## WO-engines-co-change: a change that must touch a second set of files (engines)
- **What it answers:** a change since the base that touches a file matching `changed` must also touch a file
  matching `with`. The usual pair is a public surface and its doc.
- **The engine:** git, with a second check `co_change` beside `test_ratio`. The git entry refuses any other check, as
  it does today. Its params, both required:
  - `changed` (A): a non-empty list of globs;
  - `with` (B): a non-empty list of globs.
  Each glob is relative to the rule file's folder and is read as the rule's own `paths` are: literal outside glob
  syntax, and a glob that does not compile fails the rule. Any other param makes the rule Failed before anything runs,
  as `test_ratio`'s params do.
- **What has changed since the base:** a file counts as changed when it is either of these:
  - in ccvcslib's `changes` from the base to the working tree. That covers staged and unstaged work: modified,
    added, deleted, renamed and type-changed files;
  - an untracked file git does not ignore (`untracked_entries`).
  A renamed file counts under its new path. It counts under its old path too when nothing is left there: a copy's
  source is still there, unchanged. A binary file counts like any other. Paths are taken relative to the rule file's
  folder, and a file outside that folder does not count.
- **A and B:** A is the changed files that match `changed` and that the rule's scope keeps (`Rule::applies`). B is
  the changed files that match `with`, whether the rule's scope keeps them or not.
- **A finding:** one per rule, when A is not empty and B is empty.
  - **Path:** the first file of A in path order.
  - **Line:** that file's first added line. It has none when the file has no added line: deleted, only lines
    removed, binary, or renamed with no edit.
  - **What:** `<n> file(s) matching changed changed since the base (<first path>[ and <n-1> more]), and no file
    matching with did (<the with globs>)`.
  - **Fix:** the rule's own.
- **When it does not run:** with no base the rule is NotAvailable with the only-with-base why, never clean, as
  `test_ratio` is. A base that names no revision makes the rule Failed, as for `test_ratio`.
- **Runs and counts:** it runs alone, and no check run is counted, as for `test_ratio` (SPEC-savings, under K).
- An example:

```toml
[[rule]]
id = "interface-doc"
engine = "git"
check = "co_change"
severity = "warning"
fix = "Update docs/INTERFACE.md to match the public surface you changed, or say in the change why it needs none."
params = { changed = ["crates/*/src/lib.rs"], with = ["docs/INTERFACE.md"] }
```

## WO-report-git-findings: the base filter keeps a git rule's findings (report)
- Under `--base`, a finding whose engine is `git` is kept whatever its line. Its check judged the change itself, so
  where the finding sits need not be an added line: a `co_change` finding on a deleted file has no added line to sit
  on. Every other finding is filtered as SPEC-report WO-report-3 says. `test_ratio`'s finding sits on an added line
  already, so its result does not change.
- The same holds in both modes of `--base` (milestone tao 10, ADR 0011): under the comparison a git rule is a change
  rule, never run on the base, and its findings are kept as they come.

## WO-report-no-line: a finding with no line under `--base` (report)
- Under `--base`, a finding with no line is kept when its file has at least one added line since the base, or is
  untracked or added since the base, and dropped otherwise, so a file that only lost lines brings none. This is what
  SPEC-engines-common says under a finding with no line under `--base`. A layer finding is of this kind, and so is
  cargo-audit's on `Cargo.lock`.
- This is the added-lines mode (`--added-lines`) since milestone tao 10. By the comparison, the default, a finding
  with no line is new when the base's run of its rule gives none with the same path and `what` (SPEC-report
  WO-report-3; ADR 0011).
- Before this order, `keep_added` dropped every finding with no line except git's and one under an untracked nested
  repository, so no layer finding was reported under `--base`. git gives a file added empty or binary no added lines,
  so the base filter takes the files added since the base from ccvcslib's `changes` as wholly added (SPEC-report
  WO-report-3).

## WO-engines-clippy-one-pass: every clippy rule in one pass (engines)
- **Today,** measured on cctao 0.5.0 with standard@1 on a one-crate throwaway repository:
  - The six clippy rules that take no params share one `cargo clippy`, with one `--warn` each, and the findings are
    split back to each rule by `code.code`.
  - `tm-rust-nesting` (`max_nesting`) runs a second `cargo clippy` of its own, because its threshold is written as
    `clippy.toml` in a temporary `CLIPPY_CONF_DIR` for that run.
  - house@2's clippy rules take no params, so they join the first pass.
- **The change:** a rule that sets `max_nesting` shares the pass too. The shared pass runs with that
  `CLIPPY_CONF_DIR` set. Three conditions must all hold, or the rule runs alone, as today:
  - every member of the group that sets `max_nesting` sets the same value;
  - no `clippy::excessive_nesting` member of the group leaves `max_nesting` unset. Alone such a rule's lint has no
    threshold, and clippy turns `excessive_nesting` off without one, so the pass's threshold would give it findings
    it does not get alone;
  - clippy reads no `clippy.toml` or `.clippy.toml` of the repository's own for any package of the workspace,
    meaning none in a package's folder or in any folder above it. `CLIPPY_CONF_DIR` would hide such a file from
    every other lint of the pass and change their answers. Tao asks
    `cargo metadata --no-deps --format-version 1 --offline`, in the Cargo root, for the packages' folders. When it
    cannot tell, the rule runs alone. It cannot tell when:
    - there is no Cargo root, or a look at a `Cargo.toml` while finding it fails for a reason other than nothing
      being there (SPEC-engines-common, a failed look at a root file); `cargo metadata` is then not run;
    - the command fails, or its answer cannot be read or names no package;
    - a look at a `clippy.toml` or `.clippy.toml` in a package folder or above it fails for a reason other than
      nothing being there, such as permission denied.
- **What still runs apart:** with the change, one pass answers every clippy rule of a rule file except these two:
  - a `warnings` rule, which reads every warning, so another rule's `--warn` would add to it;
  - a rule whose `allow` list differs from the others'. The `allow` items are passed after the `--warn` items so
    they win, which would turn a lint off for the whole pass.
  No rule in the shipped sets is of either kind.
- **Proof:** the shared-runs ZIT already shows that grouped findings equal the findings of each rule run alone. It
  gains two cases:
  - a `max_nesting` rule beside other clippy rules, on a crate with no clippy.toml: the findings are equal, and
    `cargo clippy` runs once;
  - the same rules on a crate with its own clippy.toml: the nesting rule runs alone, and the findings are still
    equal.
- **Counting:** unchanged. A shared run is one counted run.

## Tests (rule 11)
- **ZUT:**
  - each reader on the tool's real output, saved once as a fixture: cargo metadata for a workspace, and for a
    dev-dependency; dump-package for a `fileSystem` dependency;
  - the params checks, one case per refusal above;
  - a package's layer with nested `layers` items and with `place`;
  - co_change's A and B: a rename, a copy, a deletion, an untracked file, and a file outside the folder;
  - the finding's place, with and without an added line;
  - the git-engine findings kept under `--base`;
  - a finding with no line under `--base`: kept when its file has an added line, is untracked, or was added (empty
    included); dropped when the file is unchanged or only lost lines;
  - the clippy grouping with and without a threshold.
- **ZIT:** each on files the test makes in a throwaway repository it removes:
  - a lower package that depends, by path, on a higher one, through real cargo and through real swift (no
    registry dependency);
  - with the tool absent, NotAvailable;
  - co_change against a real base commit;
  - clippy as above.

## WO-cli-scripted-accept: make accept (cli, validation)
- One case each, by its Done number as the other engine cases are, in a throwaway repository:
  - cargo-metadata and swift-package: a lower package depending on a higher one is reported with its rule, its path
    and its fix; with the tool absent, the rule is not available;
  - co_change: a base commit and a change to A without B is reported; the same change with B is clean; with no
    `--base`, the rule is not available.
- The accept report lists each engine's version, as for the others.

## Docs (orc; the designer drafts once the batch lands)
- docs/reference/ENGINES.md gains cargo-metadata, swift-package and git's `co_change`, and the clippy pass.
- SECURITY.md says that swift-package runs the repository's Package.swift through swift, as `swift build` does, and
  that SwiftPM writes in Tao's scratch folder, not the package's `.build`.
- docs/reference/RULE_FILE.md gives the two examples above, and names the two engines in its engine list.
- docs/reference/OUTPUT.md says that under `--base` a git rule's findings are kept at any line or none, and a finding
  with no line is kept when its file has an added line, is untracked, or was added since the base. It says that
  `cctao baseline test` keeps a change case's findings the same way.
