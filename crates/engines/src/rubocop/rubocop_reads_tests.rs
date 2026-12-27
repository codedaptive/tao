// codechi:test zut
use super::rubocop_reads;
use crate::reads_at::ReadsAt;
use ports_fakes::FakeFiles;
use rules::{Engine, RelPath, Rule};
use std::path::{Path, PathBuf};

#[test]
fn rubocop_reads_lists_applicable_configs() {
    let xdg = Some("/x");
    let rows: &[(&str, Option<&str>, Option<&str>, &[&str], &[&str])] = &[
        ("no candidates", None, xdg, &[], &[]),
        ("nested and project", None, xdg, &["/h/r/app/sub/.rubocop.yml", "/h/r/.rubocop.yml", "/h/.rubocop.yml"],
            &["/h/r/.rubocop.yml", "/h/r/app/sub/.rubocop.yml"]),
        ("project dot config", None, xdg, &["/h/r/Gemfile", "/h/r/.config/.rubocop.yml", "/h/.rubocop.yml"], &["/h/r/.config/.rubocop.yml"]),
        ("project config", None, xdg, &["/h/r/gems.rb", "/h/r/.config/rubocop/config.yml"], &["/h/r/.config/rubocop/config.yml"]),
        ("home before XDG", None, xdg, &["/h/r/Gemfile", "/h/.rubocop.yml", "/x/rubocop/config.yml"], &["/h/.rubocop.yml"]),
        ("project boundary", None, xdg, &["/h/r/app/Gemfile", "/h/r/.rubocop.yml", "/x/rubocop/config.yml"], &["/x/rubocop/config.yml"]),
        ("explicit", Some("own.yml"), xdg, &["/h/r/app/own.yml", "/h/r/app/sub/.rubocop.yml"], &["/h/r/app/own.yml"]),
        ("missing explicit", Some("own.yml"), xdg, &["/h/r/app/.rubocop.yml", "/h/r/app/sub/.rubocop.yml"], &[]),
        ("outermost Gemfile", None, xdg, &["/h/r/app/Gemfile", "/h/r/Gemfile", "/h/r/.config/.rubocop.yml"], &["/h/r/.config/.rubocop.yml"]),
        ("outermost gems.rb", None, xdg, &["/h/r/app/gems.rb", "/h/r/gems.rb", "/h/r/.config/.rubocop.yml"], &["/h/r/.config/.rubocop.yml"]),
        ("Gemfile before gems.rb", None, xdg, &["/h/r/app/Gemfile", "/h/r/gems.rb", "/h/r/.rubocop.yml"], &[]),
        ("default user config", None, None, &["/h/.config/rubocop/config.yml"], &["/h/.config/rubocop/config.yml"]),
    ];
    let top = Path::new("/h").join("r");
    let folder = top.join("app");
    let mut failed = Vec::new();
    let shared = folder.join("sub").join(".rubocop.yml");
    let configs = [shared.to_str().unwrap()];
    let files = [RelPath::new("a.rb"), RelPath::new("sub/b.rb")];
    let nested = [RelPath::new("sub/a/b.rb"), RelPath::new("sub/c.rb")];
    let cases = rows.iter().map(|&row| (row, &files))
        .chain([(("shared nested config", None, xdg, &configs[..], &configs[..]), &nested)])
        .map(|((name, config, xdg_home, present, paths), inputs)| {
            let fs = present.iter().fold(FakeFiles::new(), |fs, path| fs.with_file(path, ""));
            (name, config, xdg_home, inputs, fs, Ok(paths))
        });
    for (name, config, xdg_home, inputs, fs, expected) in cases.chain([(
        "unreadable nested config", None, xdg, &files, FakeFiles::new().with_file(&shared, b"\xff\xfe"),
        Err("/h/r/app/sub/.rubocop.yml: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"),
    )]) {
        let mut rule = Rule::new("r", Engine::Rubocop, "Lint/UselessAssignment");
        rule.config = config.map(String::from);
        let at = ReadsAt {
            folder: &folder, top: &top,
            files: inputs,
            fs: &fs,
            env: &|key| match key {
                "HOME" => Some("/h".into()),
                "XDG_CONFIG_HOME" => xdg_home.map(String::from),
                _ => None,
            },
        };
        let got = rubocop_reads(&rule, &at).map_err(|why| why.replace('\\', "/"));
        let expected = expected.map(|paths| paths.iter().map(std::path::PathBuf::from).collect::<Vec<_>>()).map_err(String::from);
        if got != expected {
            failed.push((name, got, expected));
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
    if cfg!(windows) {
        let text = |paths: &[PathBuf]| paths.iter().map(|path| path.to_string_lossy().into_owned()).collect::<Vec<_>>();
        let rows = [
            (
                "Windows separators: project .config/.rubocop.yml, rubocop_reads.rs:26 first join",
                Some("Gemfile"),
                top.join(".config").join(".rubocop.yml"),
            ),
            (
                "Windows separators: project .config/rubocop/config.yml, rubocop_reads.rs:26 second join",
                Some("gems.rb"),
                top.join(".config").join("rubocop").join("config.yml"),
            ),
            (
                "Windows separators: default user config, rubocop_reads.rs:29-31",
                None,
                Path::new("/h").join(".config").join("rubocop").join("config.yml"),
            ),
        ];
        for (label, root_file, expected) in rows {
            let fs = root_file.iter().fold(FakeFiles::new().with_file(&expected, ""), |fs, name| {
                fs.with_file(top.join(name), "")
            });
            let at = ReadsAt {
                folder: &folder, top: &top, files: &files, fs: &fs,
                env: &|key| (key == "HOME").then(|| "/h".into()),
            };
            let got = rubocop_reads(&Rule::new("r", Engine::Rubocop, "Lint/UselessAssignment"), &at);
            assert_eq!(got.map(|paths| text(&paths)), Ok(text(&[expected])), "{label}");
        }
    }
}

#[test]
fn rubocop_reads_ancestor_nested_unreadable() {
    let rule = rules::Rule::new("r", rules::Engine::Rubocop, "Lint/UselessAssignment");
    let at = ReadsAt {
        folder: Path::new("/repo/pkg"), top: Path::new("/repo"), files: &[RelPath::new("a/b/c.rb")],
        fs: &FakeFiles::new().with_file("/repo/pkg/a/b/.rubocop.yml", b"\xff\xfe"),
        env: &|_| None,
    };
    let expected = if cfg!(windows) {
        r"/repo/pkg\a\b\.rubocop.yml: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"
    } else {
        "/repo/pkg/a/b/.rubocop.yml: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"
    };
    assert_eq!(rubocop_reads(&rule, &at), Err(expected.into()));
}

#[test]
fn rubocop_reads_explicit_config_nested_unreadable() {
    let mut rule = Rule::new("r", Engine::Rubocop, "Lint/UselessAssignment");
    rule.config = Some("a/b/own.yml".into());
    let at = ReadsAt {
        folder: Path::new("/repo/pkg"), top: Path::new("/repo"), files: &[],
        fs: &FakeFiles::new().with_file("/repo/pkg/a/b/own.yml", b"\xff\xfe"),
        env: &|_| None,
    };
    let expected = if cfg!(windows) {
        r"/repo/pkg\a\b\own.yml: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"
    } else {
        "/repo/pkg/a/b/own.yml: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"
    };
    assert_eq!(rubocop_reads(&rule, &at), Err(expected.into()));
}
