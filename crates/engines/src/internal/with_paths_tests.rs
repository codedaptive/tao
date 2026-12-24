// codechi:test zut
use super::with_paths::with_paths;
use ports::Cmd;

#[test]
fn with_paths_appends_the_batch_after_the_args() {
    let cmd = Cmd {
        program: "lint".into(),
        args: vec!["check".into(), "--".into()],
        cwd: Some("repo".into()),
        env: vec![("LANG".into(), "C".into())],
        env_remove: vec!["OPTIONS".into()],
        stdin: vec![],
        timeout: None,
    };
    for (batch, args) in [
        (vec![], vec!["check", "--"]),
        (vec!["z.rs".into(), "a.rs".into()], vec!["check", "--", "z.rs", "a.rs"]),
    ] {
        let expected = Cmd {
            program: "lint".into(),
            args: args.into_iter().map(Into::into).collect(),
            cwd: Some("repo".into()),
            env: vec![("LANG".into(), "C".into())],
            env_remove: vec!["OPTIONS".into()],
            stdin: vec![],
            timeout: None,
        };
        assert_eq!(with_paths(&cmd, &batch), expected, "{batch:?}");
    }
}
