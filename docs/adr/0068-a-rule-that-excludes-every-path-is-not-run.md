# 0068. A rule that excludes every path is not run

- Date: 2026-12-20
- Decided by: the designer, on engines' fix for codegraph-kernel (Orc #10435, Coord-engines #10482, Orc #10497 and
  #10521), under Bob's house design rule 1 (2026-12-13).
- Spec change:
  - SPEC-baseline, "Which rules apply": a rule whose `exclude` covers every path (`**`, or `**/*`), or one of whose
    `outside_kits` has such a path, gets the no-file outcome without any listing and never reaches its engine. That
    outcome is not applicable for a baseline rule, and covers nothing for a repository's own rule.
  - SPEC-rules: the public `Scope::excludes_every_path`, which decides it.

## What a user sees
A rule whose excludes take in every path is reported as not applicable, or as covering nothing, before any engine
runs. Before engines 24b7e9cf, every such rule ran whenever cctao could not list the rule file's folder, and could
report clean. From 24b7e9cf until 52c70c29 only a rule with an outside kit at `**` still did, since engines'
own check read only the rule's `exclude`; from 52c70c29 engines calls `Scope::excludes_every_path`.

## Why
- Such a rule matches no file whatever the folder holds, so no listing is needed to know it. The answer is then the
  same when git cannot list the folder (SPEC-baseline: a rule with no file is never plain clean).
- An outside kit at `**` holds every file, and SPEC-rules says a rule with `outside_kits` applies only to files in
  none of them, so it matches no file either.
- The test lives in rules, beside `Scope`, because rules owns globs and scopes (house design rule 1). Engines calls
  it and keeps no copy.
- What a failed listing means for the other rules is not decided here. It waits on Bob (question
  tao-failed-listing-2).
