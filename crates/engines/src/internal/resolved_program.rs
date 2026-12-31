use std::path::{Path, PathBuf};

pub(crate) fn resolved_program(program: PathBuf, cwd: Option<&Path>, ports: crate::EnginePorts<'_>) -> PathBuf {
    let found = match program.components().count() {
        1 => ports.processes.which(program.as_os_str(), ports.env).unwrap_or(program),
        _ => match cwd {
            Some(cwd) => cwd.join(program),
            None => program,
        },
    };
    ports.files.resolve_file(&found).unwrap_or(found)
}
