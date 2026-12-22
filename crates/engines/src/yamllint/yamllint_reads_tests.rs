// codechi:test zut
use super::yamllint_reads;
use crate::reads_at::ReadsAt;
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
    for (label, config, files, want) in rows {
        let rule = Rule { config: config.map(String::from), ..Rule::new("r", Engine::Yamllint, "truthy") };
        let read = |path: &Path| files.iter().any(|at| Path::new(at) == path).then(String::new);
        let var = |name: &str| (name == "HOME").then(|| "/h".to_string());
        let at = ReadsAt {
            files: &[], folder: Path::new("/w/r/a"), top: Path::new("/w/r"), read: &read,
            fs: &ports_fakes::FakeFiles::new(), env: &var,
        };
        let want: Vec<PathBuf> = want.into_iter().map(PathBuf::from).collect();
        assert_eq!(yamllint_reads(&rule, &at), want, "{label}");
    }
}
