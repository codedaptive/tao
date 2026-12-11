# 0035. The telemetry file is called the local findings log in the docs

- Date: 2026-12-11
- Decided by: Bob, 2026-12-11, through creator #7221 (blind review round 3, Tao item 4): "'telemetry/<root>.jsonl' on
  by default: call it the local findings log and say it in First run, with how to turn it off." Keeping the folder,
  file names and state output unchanged is the designer's call.
- Spec change: SPEC-cli (WO-cli-5, Its public name). The README, the reference docs and help text call the telemetry
  files the local findings log, on by default, turned off by `cctao state off`. The files, the `cctao state` keys and
  its text line keep their names.

## Why
- Outside readers took "telemetry" to mean data sent away. The files never leave the machine, and the name should
  say so.
- Renaming the folder or the state keys would break the scripts and readers that already use them, for no gain to a
  reader who has the docs.
