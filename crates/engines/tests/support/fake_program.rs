//! `fake_program`: writes a stand-in for an engine that prints fixed lines and exits with a fixed code.

use std::fs;
use std::path::Path;

/// Writes program `name` into folder `dir`: run, it prints each of `lines` on stdout, each ended by a newline, and
/// exits with `code`. It reads no stdin and ignores its arguments. On unix it is a `/bin/sh` script `dir/name`, mode
/// 755; on Windows a batch file `dir/name.cmd`, which `procio` finds through PATHEXT, and its lines end in CRLF.
pub fn fake_program(dir: &Path, name: &str, lines: &[&str], code: i32) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let echoes: String = lines.iter().map(|line| format!("echo '{}'\n", line.replace('\'', r"'\''"))).collect();
        let path = dir.join(name);
        fs::write(&path, format!("#!/bin/sh\n{echoes}exit {code}\n")).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    }
    #[cfg(windows)]
    {
        let echoes: String = lines.iter().map(|line| format!("echo({}\r\n", batch_escaped(line))).collect();
        fs::write(dir.join(format!("{name}.cmd")), format!("@echo off\r\n{echoes}exit /b {code}\r\n")).unwrap();
    }
}

/// `line` escaped for batch's `echo`, reading quotes the way cmd.exe does: every `"` toggles the quoted state and is
/// copied as is. Outside quotes each of `^ & | < > ( )` gets a `^` before it; inside quotes cmd.exe takes them
/// literally, so they are copied as is (a `^` there would be printed). `%` is doubled everywhere, since a batch file
/// expands `%` before it reads quotes.
#[cfg(windows)]
fn batch_escaped(line: &str) -> String {
    let mut quoted = false;
    line.chars().fold(String::new(), |mut out, c| {
        match c {
            '%' => out.push_str("%%"),
            '"' => {
                quoted = !quoted;
                out.push(c);
            }
            '^' | '&' | '|' | '<' | '>' | '(' | ')' if !quoted => {
                out.push('^');
                out.push(c);
            }
            _ => out.push(c),
        }
        out
    })
}
