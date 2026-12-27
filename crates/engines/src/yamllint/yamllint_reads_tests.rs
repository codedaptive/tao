// codechi:test zut
use super::yamllint_reads;
use crate::reads_at::ReadsAt;
use ports_fakes::FakeFiles;
use rules::{Engine, Rule};
use std::path::{Path, PathBuf};

type Row<'a> = (&'a str, Option<&'a str>, Vec<&'a str>, Vec<&'a str>);

#[test]
fn yamllint_reads_lists_the_base_config() {
    let rows: Vec<Row> = vec![
        ("no config anywhere", None, vec![], vec![]),
        (".yamllint in the folder", None, vec!["/w/r/a/.yamllint"], vec!["/w/r/a/.yamllint"]),
        (".yamllint.yaml in the folder", None, vec!["/w/r/a/.yamllint.yaml"], vec!["/w/r/a/.yamllint.yaml"]),
        (".yamllint.yml in the folder", None, vec!["/w/r/a/.yamllint.yml"], vec!["/w/r/a/.yamllint.yml"]),
        ("the nearest wins", None, vec!["/w/r/a/.yamllint.yml", "/w/r/.yamllint"], vec!["/w/r/a/.yamllint.yml"]),
        ("the top's config", None, vec!["/w/r/.yamllint"], vec!["/w/r/.yamllint"]),
        ("nothing above the top", None, vec!["/w/.yamllint"], vec![]),
        ("no user config", None, vec!["/h/.config/yamllint/config"], vec![]),
        ("the rule's config blocks discovery", Some("own.yaml"), vec!["/w/r/a/own.yaml", "/w/r/a/.yamllint"], vec!["/w/r/a/own.yaml"]),
        ("the rule's config that does not exist", Some("own.yaml"), vec!["/w/r/a/.yamllint"], vec![]),
    ];
    let cases = rows.into_iter().map(|(label, config, files, paths)| {
        let fs = files.into_iter().fold(FakeFiles::new(), |fs, path| fs.with_file(path, ""));
        (label, config, fs, Ok(paths.into_iter().map(PathBuf::from).collect::<Vec<_>>()))
    });
    for (label, config, fs, want) in cases.chain([(
        "unreadable nearest config", None,
        FakeFiles::new().with_file("/w/r/a/.yamllint.yml", b"\xff\xfe").with_file("/w/r/.yamllint", ""),
        Err("/w/r/a/.yamllint.yml: cctao cannot read it: not UTF-8 text; exceptions go in the rule file".into()),
    )]) {
        let rule = Rule { config: config.map(String::from), ..Rule::new("r", Engine::Yamllint, "truthy") };
        let var = |name: &str| (name == "HOME").then(|| "/h".to_string());
        let at = ReadsAt {
            files: &[], folder: Path::new("/w/r/a"), top: Path::new("/w/r"),
            fs: &fs, env: &var,
        };
        let got = yamllint_reads(&rule, &at).map_err(|why| why.replace('\\', "/"));
        assert_eq!(got, want, "{label}");
    }
}

#[test]
fn yamllint_reads_explicit_config_nested_unreadable() {
    let mut rule = Rule::new("r", Engine::Yamllint, "truthy");
    rule.config = Some("a/b/own.yml".into());
    let at = ReadsAt {
        folder: Path::new("/h/r/app"), top: Path::new("/h/r"), files: &[],
        fs: &FakeFiles::new().with_file("/h/r/app/a/b/own.yml", b"\xff\xfe"), env: &|_| None,
    };
    let expected = if cfg!(windows) {
        r"/h/r/app\a\b\own.yml: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"
    } else {
        "/h/r/app/a/b/own.yml: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"
    };
    assert_eq!(yamllint_reads(&rule, &at), Err(expected.into()));
}
