# 0138. The comparison reads only the base files a key needs

- Date: 2026-12-27
- Decided by: Orc-Tao, where the spec left it open (#17776, with its Chose line, and #17794), on creator #17773's
  sample of the git runs per base-file read. Designer-Tao read it as within SPEC-report (decision fact d42b4abd,
  #17797 to Director-Tao #17795) and wrote this text.
- Spec change:
  - SPEC-report, the comparison (`keep_caused`): it asks for the bytes of each base file a key needs, a new
    sub-bullet says which files those are, and when a read stops the comparison.
  - SPEC-report, `ReportError`: `Vcs` names the bytes of a base file the comparison reads.
  - SPEC-report, A finding's key: "a file that cannot be read has empty text" is split in two. A file with no bytes
    to give has empty text (at the head, any file `Files::read_no_follow` does not read; at the base, a link, a
    gitlink, a folder, a path under a link, or no file). A base read that fails is `ReportError::Vcs` (Orc-Tao
    #17806, from report's preflight #17802).

## What changes
- **Before,** the comparison read every base file that held a base finding with a line, one Repo read per file. Each
  read is several git runs. A read that failed stopped the report with `ReportError::Vcs`, even for a file whose
  findings could not meet any head finding.
- **Now** it reads a base file only when a base finding with a line in it, of a rule that is not a change rule, has
  the rule and path of a head finding (the path as the head names it, after a rename). A file that is not read
  cannot stop the report.

## Why
- **The result is the same.** A key holds its rule and path. A base finding whose rule and path no head finding has
  meets no head finding's key, whatever its text, so its text changes nothing. A finding with no line has no text in
  its key, and a change rule's findings are kept as they come.
- **The spec said "each base file's bytes" without saying which files.** The narrower reading is the one the
  comparison needs, and it costs fewer git runs on every `--base` check.
- **A failure stays loud where it matters.** A read the comparison needs that fails still stops the report, and a read
  that gives no bytes is still empty text (A finding's key).

## Not chosen
- **One Repo call that reads many paths at one revision in one git run.** It would change SPEC-layers' What ports
  promises and the ports contract suite. It is on the next-review list for the performance milestone.

## Unchanged
- `ReportError::Vcs` for the working-copy top, the added lines, the untracked entries and the paths changed since
  the base.
- Head files are read through `Files::read_no_follow`, and a head file that cannot be read has empty text.
