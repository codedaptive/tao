# 0008. Layers from build manifests, co-change, and clippy in one pass

- Date: 2026-12-01
- Decided by: Bob required the three checks, through creator, as tao's one milestone. He confirmed that path
  dependencies are read through `cargo metadata` and `swift package dump-package`, with no parser of Tao's own. The
  designer decided the details below, as creator asked.
- Spec change:
  - A new `SPEC-scripted-checks.md`, with four parts:
    - the engines `cargo-metadata` and `swift-package`, check `layers`, params `layers` and `place`;
    - git's second check `co_change`, params `changed` and `with`;
    - the base filter keeping a git rule's findings;
    - clippy's `max_nesting` rule joining the shared pass.
  - Lines that point to it from `SPEC-rules.md` (the `Engine` list), `SPEC-engines.md` (the clippy pass),
    `SPEC-engines-common.md` (what cannot share), `SPEC-baseline.md` (the git entry) and `SPEC-report.md` (WO-report-3).
  - `SPEC-savings.md`, under K: a run whose output no agent would read is not counted. These are the git entry's
    checks, which the code already left out but the spec never named, and the two layer engines.

## Why
- codeteam is moving its built-in landing checks into the tools that own them. Its layer check read Cargo.toml and
  Package.swift as text, and ast-grep cannot read TOML. Moving the check into a cctao rule file therefore left Rust
  layering unchecked. Its doc check (a public surface changed without its doc) had no tool at all.
- **Layers, two engines and not one:** availability is a property of an engine, and it names the program the engine
  runs. With one `layers` engine needing both cargo and swift, a Rust-only machine would be not available for a
  Swift reading it never needed. A repository holding both languages writes the params twice. That is the cost.
- **The params belong to the rule, with no new top-level key:** the layer list sits with the rule that enforces it, and
  the rules crate gains no new key to read and check.
- **`--offline` is added** to the `cargo metadata` command creator named, because nothing in daily work reaches the
  network. With `--no-deps`, cargo resolves nothing anyway.
- **No line on a layer finding:** neither tool gives one, and finding the line would mean reading the manifest. A
  finding with no line is new under `--base` when its manifest gained lines. A manifest that adds a dependency gains
  lines.
- **Co-change is a git check:** it judges the change, as `test_ratio` does. With no base it is not available, never
  clean, as `test_ratio` is. The orchestrator suggested Failed; not available is the answer the spec already gives for
  the same case.
- **Co-change counts deleted, renamed and binary files:** a deleted public file whose doc did not change is the
  case the check exists for. Such a file has no added line, so the report keeps a git rule's findings under `--base`
  whatever their line. `test_ratio` already sits on an added line, so its result does not change.
- **Clippy:** creator reported one `cargo clippy` per rule. That was measured on cctao 0.5.0 with standard@1 on a
  throwaway crate, and it is not what happens. Six of the set's seven clippy rules share one pass already, which the
  spec has required since the shared-runs order. The seventh, `tm-rust-nesting`, ran a second pass of its own,
  because its threshold travels as a temporary `CLIPPY_CONF_DIR`. That rule now joins the pass, which is one pass for
  standard@1 and house@2 together. It still runs alone when the repository has its own clippy.toml. Setting
  `CLIPPY_CONF_DIR` hides that file from every other lint, and copying it into the temporary one would break the rule
  that a config is pointed at, never copied.

## Not chosen
- **An ast-grep rule over the manifests:** ast-grep rejects TOML, and Package.swift is code, not data.
- **Reading Cargo.toml in Tao:** Tao parses nothing itself. Bob confirmed reading through the build tools instead.
- **Sharing a `warnings` rule, or rules whose `allow` lists differ:**
  - a `warnings` rule reads every warning, so another rule's `--warn` would add findings to it;
  - an `allow` item comes after the `--warn` items, so it would turn a lint off for the whole pass.
  No rule in the shipped sets is of either kind, so the extra pass this costs is rare.
- **Co-change by file pairs** (each source to its own doc): creator asked for sets, A and B. A repository with
  several pairs writes several rules.
