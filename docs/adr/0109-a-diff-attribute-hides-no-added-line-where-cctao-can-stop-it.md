# 0109. A diff attribute hides no added line where cctao can stop it

- Date: 2026-12-24
- Decided by: the designer while Bob was away, in milestone tao 4, on Orc's recommendation (#15196, corrected in
  #15210 and #15219 from Coord-engines #15208). procio found it (#15194) while checking ADR 0107's git row against
  ccvcslib 1.3.1's source.
- Spec change:
  - SPEC-engines-common, "No silencer is honoured unseen": the git row says every cctao diff comes from ccvcslib,
    states the attribute case, and names the switch that turns it off.
  - SPEC-report, Added lines: a stated limit for text files that `.gitattributes` marks `-diff`, `binary` or
    `diff=<driver>`, under `--base` and in the git engine's change checks.

## What changes
- Every diff cctao uses is ccvcslib's: `added_lines` and `changes`, for `--base` and for the git engine's change
  checks (`co_change_of.rs:27-31` takes its patch from `Repo::changes`). They already pass `--no-ext-diff` and
  `--no-textconv` (`git_added_lines.rs:31,34`, `git_changes.rs:39,40`), so textconv and external drivers never ran.
- An attribute that marks a text file `-diff`, `binary` or `diff=<driver>` still makes git give that file no added
  lines, so its new findings were dropped unseen.
- `Vcs::added_lines` and `Vcs::changes` take no option (`ccvcslib-api vcs_reads.rs:659,734`). So cctao can neither
  turn this off nor refuse it, and SPEC-report states it (ADR 0107, 3).
- The switch to ask ccvcslib for is git's attribute source set to an empty tree (`--attr-source=<empty tree>` or
  `GIT_ATTR_SOURCE`). It leaves every attribute unspecified, while git's content check still treats a real binary
  file as binary. The installed git is 2.54, so the switch needs a probe there first. The request is listed for Bob
  as ccvcslib's, with engines' F1 and F2.

## Why
- Refusing would mean cctao matching `.gitattributes` patterns itself, or reaching git outside ccvcslib. SPEC-layers
  keeps git behind ccvcslib, and a second matcher could disagree with git's. A stated limit is honest until
  ccvcslib can take the switch.

## Not chosen
- **`--text`:** it turns real binary files into text diffs.
- **A gitattributes reader in cctao, to refuse the case:** a second, partial copy of git's matching.
- **Running git directly:** it breaks SPEC-layers' rule that git is reached through ccvcslib.
