// codechi:test rit
use procio::Cmd;

const ALLOWLIST: &[(&str, &str)] = &[
    ("engines", "procio"),
    ("engines", "ccvcslib"),
];

#[test]
fn layer_allowlist_only_shrinks() {
    let today = [("engines", "procio"), ("engines", "ccvcslib")];
    for row in ALLOWLIST {
        assert!(today.contains(row), "allowlist row added: {} -> {}", row.0, row.1);
    }
}

#[test]
fn layer_dependencies() {
    let mut cmd = Cmd::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
    cmd.args = [
        "metadata",
        "--format-version",
        "1",
        "--no-deps",
        "--offline",
        "--manifest-path",
        concat!(env!("CARGO_MANIFEST_DIR"), "/../../Cargo.toml"),
    ]
    .into_iter()
    .map(Into::into)
    .collect();
    let output = procio::run(&cmd).unwrap();
    assert_eq!(output.code, Some(0), "cargo metadata: {}", String::from_utf8_lossy(&output.stderr));
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert_eq!(crate::layer_judge::layer_judge(&stdout, ALLOWLIST), Vec::<String>::new());
}
