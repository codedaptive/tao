# 0079. Files reads and sets a file's mode

- Date: 2026-12-22
- Decided by: the designer, answering Orc #12557 on cli #12552 (milestone tao 1). cli's `write_import` rollback
  conditions (cli CONDITIONS 1581-1584) and `write_new`'s partial-write condition (1589) need cli's whole-file writes
  to run through `Files`, so a test can make a write fail. No document settled how the file's mode crosses the port.
- Spec change:
  - SPEC-layers, What ports promises: `FileInfo.mode` (`Option<u32>`, permission bits on unix, `None` elsewhere), and
    `Files::write_new_file` gains `mode: Option<u32>`.
  - SPEC-cli WO-cli-4: "How cli writes a whole file" replaces "The cli writes files with std".

## Why
- **The mode is the guarantee the port had to carry.** cli's `write_through_temp` creates its temporary file
  owner-only, sets `0o600` through the handle while writing, then sets the mode the file ends with, so the umask never
  narrows it. A rewritten rule file or `pyproject.toml` keeps the mode it had. A port without modes would have dropped
  all of that (my #12316 named it). `write_new_file` with `Some(m)` does those steps in that order, through the
  handle.
- **Shaped like identity:** a unix value and `None` elsewhere, as SPEC-platforms sets no mode on Windows.
- **`None` keeps every caller as it is.** engines' callers make scratch files and pass `None`, and their files keep
  the default create mode.
- **A partial file is never left.** host's `write_new` already removes the file it made when the write fails, and
  cli's import relies on the same. The promise now says so for a failed mode set too.
- **One change in what users see:** the rename is `Files::rename`, which refuses a folder or a link to a folder at the
  path, where `std::fs::rename` on unix would replace the link. That case now fails naming the path, and the
  temporary file is removed. A file or a link to a file at the path is still replaced, and nothing is written through
  a link either way.
- **Not chosen:**
  - A cli-only seam (the writes passed to `write_import` as parameters, as cli's state-race lines got in #12559).
    `Files::rename` exists for these writes (#12316). Leaving cli on std would keep a second copy of host's
    create-and-remove write (house rule 1), and leave `rename` with no caller.
  - The looks under the home folder stay on std for another reason: `FileKind::Link` cannot say "any reparse point"
    (#12559).
