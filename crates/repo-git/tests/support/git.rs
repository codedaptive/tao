use ports::Person;
use std::path::Path;

pub fn git(root: &Path, dir: &Path, person: &Person, args: &[&str]) -> String {
    let mut command = procio::Cmd::new("git");
    for (key, _) in std::env::vars_os() {
        if key.to_string_lossy().starts_with("GIT_") {
            command.env_remove.push(key);
        }
    }
    command.cwd = Some(dir.to_owned());
    command.env = vec![
        ("HOME".into(), root.into()),
        ("GIT_CONFIG_NOSYSTEM".into(), "1".into()),
        ("GIT_CONFIG_GLOBAL".into(), root.join("empty-config").into()),
        ("GIT_AUTHOR_NAME".into(), person.name.as_str().into()),
        ("GIT_AUTHOR_EMAIL".into(), person.email.as_str().into()),
        ("GIT_AUTHOR_DATE".into(), person.date.as_str().into()),
        ("GIT_COMMITTER_NAME".into(), person.name.as_str().into()),
        ("GIT_COMMITTER_EMAIL".into(), person.email.as_str().into()),
        ("GIT_COMMITTER_DATE".into(), person.date.as_str().into()),
    ];
    command.args = ["-c", "commit.gpgsign=false", "-c", "init.defaultBranch=main"]
        .into_iter()
        .chain(args.iter().copied())
        .map(Into::into)
        .collect();
    let output = procio::run(&command, &host::SystemClock::default())
        .unwrap_or_else(|e| panic!("git {args:?}: {e}"));
    assert!(output.code == Some(0), "git {args:?}: {}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8(output.stdout).unwrap().trim_end_matches('\n').to_owned()
}
