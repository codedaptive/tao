use crate::file_error_io::file_error_io;
use super::import_hash::import_hash;
use crate::home_files::ImportRecord;
use crate::ruff_import::pyproject::put_back_ruff_tables;
use crate::write_through_temp::write_through_temp;
use std::io::{self, Write};
use std::path::Path;

pub(super) fn put_tables_back(
    files: &dyn ports::Files,
    record: &ImportRecord,
    pyproject: &Path,
    out: &mut dyn Write,
) -> io::Result<()> {
    let now = files.read_text(pyproject).map_err(|e| file_error_io(pyproject, &e))?;
    let recorded = record.written.iter().find(|file| Path::new(&file.path) == pyproject);
    let exact = recorded.is_some_and(|file| file.hash == import_hash(now.as_bytes()));
    let put = put_back_ruff_tables(&now, &record.cut, exact);
    let mode = files.read_info(pyproject).map_err(|e| file_error_io(pyproject, &e))?.mode;
    write_through_temp(files, pyproject, put.text.as_bytes(), mode)?;
    let _ = writeln!(out, "put the [tool.ruff] tables back into {}", pyproject.display());
    for line in &put.said {
        let _ = writeln!(out, "{line}");
    }
    Ok(())
}
