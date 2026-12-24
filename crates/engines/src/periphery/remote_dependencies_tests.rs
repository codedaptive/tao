// codechi:test zut
use super::remote_dependencies;
use procio::Output;

#[test]
fn remote_dependencies_cases() {
    let rows: [(&str, &[u8], Option<Vec<&str>>); 9] = [
        ("remote and local", include_bytes!("fixtures/dump_package_remote.json"), Some(vec!["dep"])),
        ("remote and local binary targets", include_bytes!("fixtures/dump_package_binary.json"), Some(vec!["binary target Bin (https://example.invalid/Bin.xcframework.zip)"])),
        ("no dependencies", include_bytes!("fixtures/dump_package_clean.json"), Some(vec![])),
        (
            "registry and source control before binaries",
            br#"{"dependencies":[{"registry":[{"identity":"z"}]},{"sourceControl":[{"identity":"a"}]}],"targets":[{"type":"binary","name":"B","url":"https://example.invalid/b"}]}"#,
            Some(vec!["z", "a", "binary target B (https://example.invalid/b)"]),
        ),
        ("missing dependencies", br#"{"targets":[]}"#, None),
        ("missing targets", br#"{"dependencies":[]}"#, None),
        ("bad identity", br#"{"dependencies":[{"registry":[{"identity":1}]}],"targets":[]}"#, None),
        ("bad target", br#"{"dependencies":[],"targets":[{"type":"binary","name":1}]}"#, None),
        ("not JSON", b"not JSON", None),
    ];
    for (label, stdout, expected) in rows {
        let out = Output { code: Some(0), stdout: stdout.to_vec(), stderr: vec![] };
        match expected {
            Some(expected) => assert_eq!(remote_dependencies(&out).unwrap(), expected, "{label}"),
            None => assert!(remote_dependencies(&out).unwrap_err().why.as_bytes().ends_with(stdout), "{label}"),
        }
    }
}
