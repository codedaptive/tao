# 0054. ports holds its traits' types; fakes, git and the host get crates; the environment is data

- Date: 2026-12-17
- Decided by: the designer while Bob was away, writing wave 1 from wave 0's measurements (Orc-Tao #8549). ports and
  repo-git in the procio lane are creator's (#8353). ports-fakes and host are new, and their manifest lines go to
  creator when they exist.
- Spec change: SPEC-layers.
  - An `interface` crate holds its traits and the plain types they take and give.
  - Logic and pure code read no environment variable; the program passes what they need.
  - The planned crates: ports, ports-fakes, repo-git and host.
  - rules parses the rule file's text, and its callers read the file through `Files`.

## Why
- **Plain types in the interface crate:** the traits need types of their own (`Cmd`, `Output`, their errors, `Oid`).
  - Today those types live in procio and report, so a trait taking them would make ports depend on an
    implementation or on logic.
  - The brief's "traits only" is about behaviour: no code that does work. A separate `data` crate for a handful of
    types would add a crate and a link and buy nothing.
- **ports-fakes as its own crate:** a fake is an implementation, even an in-memory one, so it cannot sit in an
  `interface` crate.
  - Keeping the fakes and the contract suites together means each suite is written once, beside the stand-in it must
    keep honest (house rule 6).
  - Logic crates take it only as a dev dependency, which the layer check does not judge.
- **host for `Files` and `Clock`:** procio is "the one place that runs another program", and repo-git is git, so
  neither is the place for the disk and the clock.
  - wave 0 found six temp-path makers and their drop helpers in engines; host is their one home.
  - procio's deadline tests read the clock through `Clock`, so they stop sleeping on the real one.
- **The environment as data:** wave 0 found logic reading variables inline (engines' cargo_audit and hadolint).
  engines' run_rules_counted_with already takes them as values. A trait for something the program can read once
  and pass in would be an interface with nothing behind it worth faking.
- **rules parses, its callers read:** rules is `pure`, which may depend on `data` alone, so it cannot use `Files`.
  Every caller of `RuleFile::read` is in cli, which joins `host` in.
