# 0078. What ports promises for rename, append, identity and init

- Date: 2026-12-22
- Decided by: the designer, answering Orc #12278, #12285, #12295 and #12308 in #12297 and #12316, while the lanes
  moved cli and engines onto the ports (milestone tao 1). Written into the spec on Orc #12523, for finding
  mppvpoxy#1: ADR 0043 (Bob, 2026-12-11) has a change to a zone's public surface carry a SPEC section and an ADR.
  The four items reached develop at cd11ef67 with no section.
- Spec change:
  - SPEC-layers gains "What ports promises", with a section each for `Files::rename`, `Files::append`,
    `FileInfo.identity` and `Repo::init`. Their contract suites in ports-fakes already test these promises.
  - SPEC-layers' allowlist and procio-clock lines say what develop holds now. The allowlist is empty, and procio
    takes its `Clock` from the caller and owns none. SPEC-procio's `run` signature and dependency line match the code.

## Why
- **`rename` replaces what is at `to`,** as `std::fs::rename` does. cli's write through a temporary file and its
  settings move rely on that, and a rename that refused an existing file would break them.
- **`append` keeps every check of cli's own append.** cli's log writes moved onto it, and SPEC-cli and SPEC-savings
  promise that a link at a log is never written through. The first draft of `append` only opened for append and made
  a missing file, which would have dropped that promise. So the port does what cli's own append did:
  - it opens without following a link (`O_NOFOLLOW` on unix, `FILE_FLAG_OPEN_REPARSE_POINT` and a check of the
    handle on Windows);
  - it makes the file only when it is still absent;
  - it refuses a handle that is not a regular file, or on unix not the file it looked at first.
  When code moves onto a port, the port has to keep every guarantee the old code gave.
- **`identity` is unix only.** SPEC-cli promises the folder-identity check on unix only, because stable std gives no
  file identity on Windows. `None` therefore means the platform cannot tell, and a caller makes no identity check.
  It never means two entries are the same or different. Windows identity through the file-information call that
  host already makes is left for a later review.
- **`init` succeeds on a folder that is already a repository**, as `git init` does, and leaves its HEAD alone. It
  refuses a missing folder rather than making one, so a caller cannot start a repository somewhere it did not mean
  to.
- **Earlier answer corrected:** #12316 said no spec line was owed, because the spec names no ports method.
  ADR 0043 says otherwise for new surface. The older methods are still promised by their contract suites alone.
  Each gets its section when a change touches it, so this ADR adds no section for them.
