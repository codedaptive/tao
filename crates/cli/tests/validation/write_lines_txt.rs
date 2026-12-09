//! `write_lines_txt`: `write_head_into`'s tested-lines file, `00-lines.txt`, which `scripts/accept.sh` reads. Its unit tests
//! are in write_lines_txt_tests.rs.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

/// Writes `rows` into `parts/00-lines.txt`, one per line, each ending in a newline. `None` (the listing failed)
/// removes a `00-lines.txt` an earlier call wrote, so accept.sh says the tested lines were not recorded rather than
/// reading stale rows; no file there is fine. Panics when the write or the removal fails.
pub fn write_lines_txt(parts: &Path, rows: Option<&[String]>) {
    let lines_txt = parts.join("00-lines.txt");
    match rows {
        Some(rows) => fs::write(&lines_txt, rows.join("\n") + "\n").expect("write the tested-lines rows"),
        None => match fs::remove_file(&lines_txt) {
            Err(e) if e.kind() != ErrorKind::NotFound => panic!("remove the stale tested-lines rows: {e}"),
            _ => {}
        },
    }
}
