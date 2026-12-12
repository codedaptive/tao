# 0049. line_refs lists files through ccvcslib and cctao finds the references

- Date: 2026-12-12
- Decided by: the designer, from engines' line_refs preflight (engines #8203, answered #8207). It takes the lane's
  pick, with one change to the extension rule. It replaces ADR 0047's "git does the reading" for `line_refs` only.
- Spec change (SPEC-text-and-change-rules, WO-engines-line-refs):
  - Who reads: ccvcslib's `tracked_entries` and `untracked_entries` list the files. cctao reads the rule's files
    from the working tree and finds the references with its fixed pattern, using Rust's regex crate as
    `change_adds` does. A file with a NUL in its first 8000 bytes is binary: it is not searched, though a reference
    can still name it. A line count is the file's number of lines, a last line with no line ending counting as one.
  - An extension holds only the path's characters other than `/`, and does not start or end with `.`. Anything
    else is refused before anything runs.

## Why
- ADR 0047 had `git grep` and `git ls-files` do the reading. engines runs no git of its own: every git question
  goes through ccvcslib and its environment policy (SPEC-engines, header; Tao plan step 2), and ccvcslib has no grep.
  Running git through procio for this one check would break that. Asking for a grep in ccvcslib would put a
  1.2.0 feature on another team's release for a fixed-pattern search.
- A fixed pattern over a line is a match, not a parser: cctao still reads no Markdown or code structure, as
  `change_adds` matches its patterns over added lines (ADR 0047). The mission's line "it parses nothing itself"
  is about the languages the engines read. Bob has not seen this reading; it goes on his list, reversible until
  built.
- `git grep -c` with no pattern is not a line count; the count from the text is the one meant.
- The binary rule is git's (`-I`), kept so the findings are the ones `git grep -I` would have given.
- Extensions: an extension is the tail of a path, so it may hold what a path may, other than `/`. `c++` and
  `d.ts` are real extensions. engines' first pick (letters, digits and `_`) would have refused them.
