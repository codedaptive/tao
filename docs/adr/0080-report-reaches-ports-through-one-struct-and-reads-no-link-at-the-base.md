# 0080. report reaches its ports through one struct, and reads no link at the base

- Date: 2026-12-22
- Decided by: the designer, answering Orc #12781 on finding sqkyupuv (wave4-report-ports, develop 0d928447),
  milestone tao 1. Bob is away; these are the calls the spec and the house rules make plain.
- Spec change:
  - SPEC-report: the dependency line, `ReportError::Vcs(ports::RepoError)`, and `keep_caused` and the two builders
    as built in 0d928447 (sqkyupuv#2). New: `ReportPorts { repo, files, clock }`, which each of the three entries
    takes last in place of its separate ports (sqkyupuv#3). "A finding's key" says that neither side follows a link,
    and names the folder case (sqkyupuv#1, #4). A ZIT line for links.
  - SPEC-layers, What ports promises: `Repo::read_no_follow_at_revision` (sqkyupuv#1).

## Why
- **The spec follows the public surface (ADR 0043).** wave4-report-ports changed three public signatures and
  `ReportError` with no spec line. The SPEC-report text now matches the code, so cli and the docs seat build from it.
- **A link has to read the same on both sides.** ADR 0064 kept the head from following links "to put both sides on
  the same footing", but the base still read a link's stored blob, its target path. So a finding in a link that
  did not change got different text at head and base, and counted as new. The base side now reads only a file, as
  the head does, and a link is empty text on both.
- **Why a no-follow read and not an entry-kind answer (Orc's pick).** report needs the bytes of a file and nothing
  for anything else. That is one promise, the exact base side of `Files::read_no_follow`. An answer that gave the
  entry's kind would need a `Folder` kind that ports' `RevisionEntryKind` lacks. Adding one would put into
  `tracked_entries`' type a kind that it never gives (repo-git refuses a folder there,
  `crates/repo-git/src/revision_entry_kind.rs`). It would also leave report two calls and a branch where one call
  answers.
  `file_bytes_at_revision` keeps its promise for cli's `git_blob_at`.
- **The link test covers every part of the path (sqkyupuv#4, confirmed).** host opens each folder below the top
  with `O_NOFOLLOW`, so a file under a linked folder reads as a link. That is the same footing again: git holds
  nothing under a link, so the base has no file there either. A rename under a linked folder is left out and its
  findings count as new, which is ADR 0064's "when in doubt, report".
- **One struct for the ports (sqkyupuv#3).** The builders took 8 and 9 arguments. report already bundles its own
  parameters to stay within clippy's default of 7 (`ReportDay`, `ListLengths`, c4eaa32f). engines takes its ports as
  one value the program builds (`EnginePorts`, `ports_of`). `ReportPorts` follows the same pattern: the program
  builds it once and passes it to every entry. `keep_caused` gets the clock it does not use, so that cli builds one
  value and every entry takes the same one.

## Not chosen
- Accepting 8 and 9 arguments: it gives up what report and engines already do, and grows with the next port.
- Changing `file_bytes_at_revision` to follow no link: it would change what cli's `git_blob_at` reads at the base
  without a question asked of cli.
