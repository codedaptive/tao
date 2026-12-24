// codechi:test zut
use super::missing_packages;
use crate::types::Stop;
use procio::Output;

#[test]
fn missing_packages_cases() {
    let missing = include_str!("fixtures/missing_packages.txt");
    let include = missing.lines().nth(1).unwrap();
    let machine = include_str!("fixtures/machine.txt");
    let rows: [(&str, &str, bool, Option<&str>); 9] = [
        ("short", "W|X|INCLUDE_FILE_NOT_FOUND", false, None),
        ("unfamiliar message", "W|X|INCLUDE_FILE_NOT_FOUND|a|1|2|3|Missing 'base.yaml'", false, None),
        ("unterminated URI", "W|X|URI_DOES_NOT_EXIST|a|1|2|3|Target of URI doesn't exist: 'package:p/a", false, None),
        ("import and include", missing, false, Some("`package:path/path.dart`")),
        ("include only", include, false, Some("`package:lints/recommended.yaml`")),
        ("package config present", missing, true, None),
        ("relative uri, no package config", machine, false, None),
        ("relative uri, package config present", machine, true, None),
        ("nothing printed", "", false, None),
    ];
    let mut failed = Vec::new();
    for (name, stdout, has_package_config, uri) in rows {
        let result = std::panic::catch_unwind(|| {
            let out = Output { code: Some(3), stdout: stdout.as_bytes().to_vec(), stderr: vec![] };
            match (missing_packages(&out, has_package_config), uri) {
                (None, None) => {}
                (Some(Stop::NotAvailable { why }), Some(uri)) => {
                    assert!(why.contains(uri), "{name}: {why:?}");
                    assert!(why.contains("`dart pub get`"), "{name}: {why:?}");
                }
                (got, _) => panic!("{name}: {got:?}"),
            }
        });
        if result.is_err() { failed.push(name); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
