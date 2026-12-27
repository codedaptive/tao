// codechi:test zut
use super::{glob_paths, Silencer, SilencerSource};
use crate::host::Host;
use crate::types::Hit;
use ports::{Output, ProcError};
use rules::RelPath;
use std::cell::Cell;
use std::path::Path;

#[test]
fn glob_paths_keeps_unique_selected_paths_in_hit_order() {
    let folder = Path::new("/repo");
    let hit = |code: &str, path: &str, line| (code.to_string(), Hit {
        path: RelPath::new(path), line: Some(line), col: Some(1), what: "diagnostic".into(),
    });
    let rows = [
        ("no glob", None, vec![hit("F401", "a.py", 1)], 0, Some((0, "[]")), Ok(vec![])),
        ("unselected", Some("*.py"), vec![hit("E711", "a.py", 1)], 1, Some((0, "[]")), Ok(vec![])),
        ("path still reported", Some("a.py"), vec![hit("F401", "a.py", 1)], 1,
            Some((1, r#"[{"code":"F401","filename":"a.py","location":{"row":2,"column":1},"message":"other"}]"#)), Ok(vec![])),
        ("first hit order", Some("*.py"), vec![hit("F401", "z.py", 1), hit("F401", "a.py", 1), hit("F401", "z.py", 2)],
            1, Some((0, "[]")), Ok(vec![RelPath::new("z.py"), RelPath::new("a.py")])),
        ("missing executable", Some("*.py"), vec![hit("F401", "a.py", 1)], 1, None, Err("ruff not found on PATH".to_string())),
    ];
    let mut failed = Vec::new();
    for (name, glob, hits, runs, output, expected) in rows {
        let silencer = Silencer {
            source: SilencerSource::Tao, file: None, setting: "per_file_ignores".into(),
            glob: glob.map(String::from), selectors: vec!["F401".into()],
        };
        let calls = Cell::new(0);
        let host = Host {
            ports: crate::fake_ports::fake_ports(),
            run: &|cmd| {
                calls.set(calls.get() + 1);
                let (code, stdout) = output.ok_or_else(|| ProcError::NotFound { program: cmd.program.clone() })?;
                Ok(Output { code: Some(code), stdout: stdout.as_bytes().to_vec(), stderr: vec![] })
            },
            on_path: &|_| true, raw_chars: &Default::default(), skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[],
        };
        let got = glob_paths(&silencer, &hits, folder, &[], None, folder, &host);
        if got != expected || calls.get() != runs {
            failed.push((name, got, calls.get()));
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
