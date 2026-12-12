# 0047. Text rules and change rules

- Date: 2026-12-12
- Decided by: the designer, from creator #8087 (Orc-Moot #65613). moot is moving its push checks onto Tao after
  1.1.0, and seven of its eight checks need rule kinds Tao lacks: text rules over every file type, and rules that
  compare the base and the working tree. Creator asked for both as Tao 1.2.0 features. The shape is the designer's
  call.
- Spec change: a new SPEC-text-and-change-rules. It adds a `ripgrep` engine (a pattern on any line) and two more
  git checks, `line_refs` (a `path:N` reference that names no line) and `change_adds` (a changed file that must add
  a line of a given shape). SPEC-savings leaves ripgrep's runs out of K.

## Why
- The mission says Tao runs engines and parses nothing; every rule names an engine that does the reading. So the
  text rule is an engine, ripgrep, rather than a matcher inside cctao. ripgrep reads every file type, skips binary
  files, prints JSON with line numbers, and is already on most machines that run agents.
- One pattern syntax: ripgrep reads Rust's regex syntax, and `change_adds` matches added lines with the same syntax,
  so a pattern means the same in both rules. git grep's syntax depends on how git was built (`-P` needs PCRE), so
  it is not offered to users.
- `line_refs` and `change_adds` are git checks beside `test_ratio` and `co_change`: git lists the files, finds the
  references and counts the lines, and ccvcslib gives the added lines. cctao only resolves and compares.
- cctao reads no Markdown structure, so `line_refs` does not know a changelog section. A history file is left out
  with `exclude`, and `only_with_base` reports only the references a change adds.
- `change_adds` sees that a line of the shape was added, not whether a version went up. Reading the version would
  mean parsing front matter, so the spec says what the rule leaves instead.
- Byte-for-byte equality with a generated copy needs the repository's own generator. A rule names an engine,
  never a command line, so that check stays moot's.
- Trailers that clear a check have no place: the rule file is the only home for an exception.
- ripgrep's `--json` output is far longer than what an agent's own `rg` prints, so counting it would inflate the
  savings; like git's checks, it is not counted.
