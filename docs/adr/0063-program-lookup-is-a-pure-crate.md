# 0063. Finding a program is a pure crate, program-path

- Date: 2026-12-19
- Decided by: the designer, on Coord-procio's pick (fix-forwards kspmrsry#3 and #5), under Bob's house design rules
  1 and 3 (2026-12-13) and milestone tao 1 (house-rule test clean-up).
- Spec change: SPEC-layers, "Tao's crates". A new `pure` crate, `program-path`, in the procio lane, holds procio's
  rules for finding the program a command names: the PATH the command runs with (from its env and env_remove), the
  names to try, and the PATHEXT extensions. procio, ports-fakes and cli's tests call it.

## Why
- ports-fakes' `Processes` fake must find a program by procio's rules, or the fake and the real thing drift
  apart, which is what the contract suites exist to stop. The fake cannot depend on procio, since one implementation
  never depends on another (SPEC-layers). cli's validation test already keeps its own copy of the names to try for
  the same reason.
- Copying the functions is ruled out (house rule 1). They cannot go in ports, since an interface crate holds
  traits and plain types only (SPEC-layers). A pure crate is the lowest level that covers all three callers, and
  an implementation and a program may both depend on a pure crate.
- The functions take plain arguments (the env pairs, the removed names, PATH and PATHEXT as `Option<&OsStr>`) and
  read no environment variable, as SPEC-layers' "The environment is data" requires.
- Moving `Cmd` and its PATH type into a data crate was rejected. It would touch about 30 callers to share three
  functions that need only plain values.
