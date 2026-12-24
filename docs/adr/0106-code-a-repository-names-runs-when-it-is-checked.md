# 0106. Code a repository names runs when it is checked

- Date: 2026-12-24
- Decided by: the designer while Bob was away, in milestone tao 4. engines' controls sort raised it (ESLint loads the
  repository's `eslint.config.*`), Orc sent it for a rating (#15072 item 1), and engines listed every such engine
  (#15174).
- Spec change: SPEC-engines-common gains "Code a repository names runs when it is checked". It names each engine
  that runs code a repository names, and how, and the engines whose config could load code and that cctao stops.

## What changes
- Nothing in the code. The spec now says what was true and unstated: fifteen engines run code the repository names,
  among them clippy (build scripts and proc macros), swift-package and Periphery (`Package.swift`), ESLint (its
  JavaScript config, and the repository's own `eslint` binary where there is one), pylint (`load-plugins`), mypy
  and RuboCop (plugins and `require`), and PHPStan (bootstrap files).

## Why
- **It comes with the engines.** clippy cannot check a crate without compiling it, and SwiftPM cannot answer
  without evaluating `Package.swift`. Running the engine yourself runs the same code.
- **A user has to know it.** Running cctao on a repository is as safe as building that repository. The spec never
  said so, which is the gap. Rated severity 2, fixed by the statement.
- **Where cctao can stop config-borne code at no loss, it already does,** and the spec lists those cases with the
  rest.

## Not chosen
- **Refusing every engine that runs repository code, or a trust mode that asks first:** it would stop clippy and
  the Swift engines on every repository, Tao's own included. That is a product call, listed for Bob's next review.
