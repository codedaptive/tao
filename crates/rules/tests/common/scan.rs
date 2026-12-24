use std::path::Path;

pub fn scan(
    rule: &Path,
    folder: &Path,
    files: &[&str],
    id: &str,
    accepted: &[i32],
    needs_output: &[i32],
) -> String {
    let mut cmd = procio::Cmd::new("ast-grep");
    cmd.args = vec![
        "scan".into(), "--custom-languages".into(), "ignore".into(),
        "--rule".into(), rule.into(), "--format".into(), "github".into(),
    ];
    cmd.args.extend(files.iter().map(std::ffi::OsString::from));
    cmd.cwd = Some(folder.to_path_buf());
    let output = procio::run(&cmd, &host::SystemClock::default()).unwrap_or_else(|error| panic!("{id}: could not start ast-grep: {error}"));
    match output.code {
        Some(code) if accepted.contains(&code) => {}
        Some(code) if needs_output.contains(&code) && !output.stdout.is_empty() => {}
        code => panic!("{id}: ast-grep exited {code:?}: {}", String::from_utf8_lossy(&output.stderr)),
    }
    String::from_utf8(output.stdout).unwrap_or_else(|error| panic!("{id}: ast-grep output was not UTF-8: {error}"))
}
