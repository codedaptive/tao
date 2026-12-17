# 0053. What a ZUT may use, and what makes a test a ZIT

- Date: 2026-12-17
- Decided by: the designer while Bob was away, on questions from wave 0's level reviews:
  - Orc-Tao #8485 (report #8482);
  - Orc-Tao #8507 (cli #8505);
  - Orc-Tao #8519 (Coord-cli #8517);
  - Kong #8530 through Orc-Tao #8532, which corrected the third answer.
  The ground is rule 11 and the house design rule, which outrank the spec.
- Spec change: SPEC-layers, tests per kind. A ZUT may use another crate's plain types and pure functions for real,
  and an interface through its fake. A test is a ZIT when it does I/O, reaches another crate's logic or
  implementation, or needs a stand-in for its own crate's code. The level follows what the test runs. I/O kept off
  only by a parameter is a refactor candidate. SPEC-cli's tests say the same for cli's worlds.

## Why
- **Plain types and pure functions:** nothing sits below them, so a test that uses them still proves one level
  (house rule 5). Rule 11 already lets a ZUT use pure code for real.
- **Pure by the function, not by the crate:** 13 cli tests call pure functions that live in logic crates (engines'
  tested_line and newer_warning, report's out_of_play and change_rule_ids).
  - A crate's kind says where side effects may live. It does not say that each of its functions has one.
  - Moving the functions to a pure crate only to change a test's level would be churn. House rule 1 moves a function
    when a caller cannot reach it, and cli reaches engines and report.
- **A stand-in for the zone's own code makes a ZIT:** rule 11 says "A test that would need a fake of the zone's own
  code is not a ZUT: it is written as a ZIT, for real". cli's worlds are cli's own code.
  - The third answer (#8520) called a test that drives a world with stand-ins a ZUT. Kong found it against rule 11
    (#8530), and the spec now follows the rule.
  - A fake of another crate's interface is what house rule 5 asks a unit test to use, so it stays a ZUT. Once wave 5
    puts a world's git, disk, process and clock seams on ports' interfaces, a test that uses ports' fakes for them
    is a ZUT.
- **Level by what the test runs:** rule 11 defines a ZUT by what it uses for real, so a function that would do I/O on
  another path does not make a test that never takes that path a ZIT.
- **A parameter that keeps a test off the disk** (cctao check's home set to None) is the hard-test warning of house
  rule 8. The I/O goes on its crate's wave list, not into a bigger test.
- **Kong's sev 3 on ADR 0052:** these decisions were first added to ADR 0052 as bullets. They are one decision about
  test levels, so they are recorded here, and ADR 0052 keeps the kinds and the layer check.
