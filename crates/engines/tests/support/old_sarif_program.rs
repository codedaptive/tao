use std::fs;
use std::path::Path;

pub fn old_sarif_program(dir: &Path, name: &str, version: &str, report_file: bool) {
    let sarif = r#"{"version":"2.1.0","runs":[{"tool":{"driver":{"name":"stub"}},"results":[]}]}"#;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let run = if report_file {
            format!("while [ \"$#\" -gt 0 ]; do\n  if [ \"$1\" = --report ]; then\n    shift\n    printf '%s\\n' '{sarif}' > \"${{1#sarif:}}\"\n    exit 0\n  fi\n  shift\ndone\nexit 1\n")
        } else {
            format!("printf '%s\\n' '{sarif}'\n")
        };
        let path = dir.join(name);
        fs::write(&path, format!("#!/bin/sh\nif [ \"$1\" = --version ]; then\n  printf '%s\\n' '{version}'\n  exit 0\nfi\n{run}")).unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
    }
    #[cfg(windows)]
    {
        let run = if report_file {
            format!(":next\r\nif \"%~1\"==\"\" exit /b 1\r\nif \"%~1\"==\"--report\" goto report\r\nshift\r\ngoto next\r\n:report\r\nshift\r\nset \"report=%~1\"\r\n>\"%report:~6%\" echo({sarif}\r\nexit /b 0\r\n")
        } else {
            format!("echo({sarif}\r\nexit /b 0\r\n")
        };
        fs::write(dir.join(format!("{name}.cmd")), format!("@echo off\r\nif not \"%~1\"==\"--version\" goto run\r\necho({version}\r\nexit /b 0\r\n:run\r\n{run}")).unwrap();
    }
}
