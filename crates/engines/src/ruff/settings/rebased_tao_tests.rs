// codechi:test zut
use super::{rebased_tao, Silencer, SilencerSource::{Project, Tao}};
use std::path::Path;

#[test]
fn rebased_tao_preserves_order_and_returns_the_first_error() {
    let entry = |source, glob: Option<&str>| Silencer {
        source,
        file: None,
        setting: if glob.is_some() { "per_file_ignores" } else { "ignore" }.into(),
        glob: glob.map(String::from),
        selectors: vec!["F401".into()],
    };
    let rows = [
        (
            "/repo", "/repo/sub",
            vec![
                entry(Tao, Some("tests/*")),
                entry(Tao, Some("*.pyi")),
                entry(Tao, Some("/x/*")),
                entry(Project, Some("tests/*")),
                entry(Tao, None),
            ],
            Ok(vec![
                entry(Tao, Some("../tests/*")),
                entry(Tao, Some("*.pyi")),
                entry(Tao, Some("/x/*")),
                entry(Project, Some("tests/*")),
                entry(Tao, None),
            ]),
        ),
        #[cfg(windows)]
        (
            r"C:\repo", r"D:\cfg",
            vec![entry(Tao, Some("tests/*")), entry(Tao, Some("other/*")), entry(Tao, Some("*.pyi"))],
            Err(r#"cannot rewrite per_file_ignores glob "tests/*" from C:\repo to D:\cfg: they are on different drives or shares"#.into()),
        ),
    ];
    for (folder, cwd, input, expected) in rows {
        assert_eq!(rebased_tao(&input, Path::new(folder), Path::new(cwd)), expected, "{folder} to {cwd}");
    }
}
