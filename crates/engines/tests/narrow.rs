// codechi:test zit
#[path = "support/disk_ports.rs"]
mod disk_ports;
#[path = "support/cargo_isolated.rs"]
mod cargo_isolated;
use std::fs;
use std::path::{Path, PathBuf};

use engines::{availability_in, run_rules_at_base, run_rules_versioned_at, Availability, RuleRun};
use rules::{Engine, RelPath, RuleFile, RuleOutcome};

#[path = "support/git.rs"]
mod git;

struct Repo(PathBuf, PathBuf);

impl Repo {
    fn new(name: &str) -> Self {
        let holder = std::env::temp_dir().join(format!("engines-narrow-{}-{name}", std::process::id()));
        fs::create_dir(&holder).unwrap();
        let path = holder.join("repo");
        fs::create_dir(&path).unwrap();
        let repo = Self(fs::canonicalize(path).unwrap(), holder);
        git::git(&repo.0, &["init", "-q"], b"");
        repo
    }

    fn write(&self, path: &str, content: &str) {
        let path = self.0.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }

    fn rule(&self, engine: &str, check: &str, scope: &str) -> RuleFile {
        RuleFile::parse(&format!("version = 1\n[[rule]]\nid = \"test\"\nengine = \"{engine}\"\ncheck = \"{check}\"\nfix = \"Fix it.\"\n{scope}"), &self.0).unwrap()
    }
}

impl Drop for Repo {
    fn drop(&mut self) { fs::remove_dir_all(&self.1).unwrap(); }
}

fn run(file: &RuleFile, repo: &Path, only: &[RelPath]) -> RuleRun {
    let mut runs = run_rules_versioned_at(file, repo, only, None, cargo_isolated::cargo_isolated(disk_ports::disk_ports(), repo)).runs;
    assert_eq!(runs.len(), 1);
    runs.remove(0)
}

fn findings(run: &RuleRun) -> Vec<rules::Finding> {
    let RuleOutcome::Findings(hits) = &run.outcome else { panic!("expected findings: {:?}", run.outcome) };
    let mut hits = hits.clone();
    hits.sort_by(|a, b| (&a.path, a.line(), a.col, &a.what).cmp(&(&b.path, b.line(), b.col, &b.what)));
    hits
}

fn assert_narrow(file: &RuleFile, repo: &Path, only: &[&str], expected: &[&str], inside: &str, outside: &str, excluded: Option<&str>) {
    let paths: Vec<_> = only.iter().map(|p| RelPath::new(p)).collect();
    let whole = run(file, repo, &[]);
    let narrowed = run(file, repo, &paths);
    let all = findings(&whole);
    assert!(all.iter().any(|hit| hit.path == RelPath::new(inside)), "inside: {all:?}");
    assert!(all.iter().any(|hit| hit.path == RelPath::new(outside)), "outside: {all:?}");
    if let Some(excluded) = excluded {
        assert!(!all.iter().any(|hit| hit.path == RelPath::new(excluded)), "excluded: {all:?}");
    }
    let cut: Vec<_> = all.into_iter().filter(|hit| paths.iter().any(|p| hit.path == *p || hit.path.as_str().starts_with(&format!("{}/", p.as_str())))).collect();
    assert_eq!(findings(&narrowed), cut, "narrowed findings");
    assert_eq!(narrowed.files, Some(expected.iter().map(|p| RelPath::new(p)).collect()), "checked files");
}

struct Case {
    engine: Engine,
    name: &'static str,
    check: &'static str,
    ext: &'static str,
    source: &'static str,
    config: Option<(&'static str, &'static str)>,
    excluded: bool,
}

fn engine_case(case: Case) {
    let repo = Repo::new(case.name);
    assert_eq!(availability_in(case.engine, &repo.0, disk_ports::disk_ports()), Availability::Available);
    let prefix = if case.engine == Engine::Actionlint { ".github/workflows/" } else { "" };
    let inside = format!("{prefix}inside.{}", case.ext);
    let outside = format!("{prefix}outside.{}", case.ext);
    let excluded = format!("{prefix}excluded.{}", case.ext);
    repo.write(&inside, case.source);
    repo.write(&outside, case.source);
    if case.excluded { repo.write(&excluded, case.source); }
    if let Some((path, contents)) = case.config { repo.write(path, contents); }
    if case.engine == Engine::Vale { repo.write("styles/.keep", ""); }
    let scope = if case.engine == Engine::Actionlint {
        "paths = [\".github/workflows/**\"]\n".to_string()
    } else {
        format!("paths = [\"*.{}\"]\n", case.ext)
    };
    let file = repo.rule(case.name, case.check, &scope);
    let cannot = matches!(case.engine, Engine::SwiftLint | Engine::Phpstan | Engine::ShellCheck | Engine::ClangTidy | Engine::Mypy);
    if case.excluded {
        assert_narrow(&file, &repo.0, &[&inside, &excluded], &[&excluded, &inside, &outside], &inside, &outside, Some(&excluded));
    } else if cannot {
        assert_narrow(&file, &repo.0, &[&inside], &[&inside, &outside], &inside, &outside, None);
    } else {
        assert_narrow(&file, &repo.0, &[&inside], &[&inside], &inside, &outside, None);
    }
}

macro_rules! case {
    ($test:ident, $engine:ident, $name:literal, $check:literal, $ext:literal, $source:expr, $config:expr, $excluded:expr) => {
        #[test]
        fn $test() {
            engine_case(Case { engine: Engine::$engine, name: $name, check: $check, ext: $ext, source: $source, config: $config, excluded: $excluded });
        }
    };
}

case!(ruff_narrow, Ruff, "ruff", "E711", "py", "value = None\nif value == None:\n    pass\n", Some(("ruff.toml", "exclude = [\"excluded.py\"]\n")), true);

#[test]
fn ruff_named_file_checks_siblings_in_its_folder() {
    let repo = Repo::new("ruff-siblings");
    assert_eq!(availability_in(Engine::Ruff, &repo.0, disk_ports::disk_ports()), Availability::Available);
    for path in ["sub/a.py", "sub/b.py", "outside.py"] {
        repo.write(path, "value = None\nif value == None:\n    pass\n");
    }
    let file = repo.rule("ruff", "E711", "paths = [\"**/*.py\"]\n");
    assert_narrow(&file, &repo.0, &["sub/a.py"], &["sub/a.py", "sub/b.py"], "sub/a.py", "outside.py", None);
}
#[test]
fn pylint_narrow() {
    let repo = Repo::new("pylint");
    assert_eq!(availability_in(Engine::Pylint, &repo.0, disk_ports::disk_ports()), Availability::Available);
    repo.write(".pylintrc", "[MAIN]\nignore=excluded.py\n");
    for path in ["inside.py", "excluded.py", "outside.py"] {
        repo.write(path, "value = None\nif value == None:\n    pass\n");
    }
    let file = repo.rule("pylint", "C0121", "paths = [\"*.py\"]\n");
    assert_narrow(&file, &repo.0, &["inside.py", "excluded.py"], &["excluded.py", "inside.py"], "excluded.py", "outside.py", None);
}
#[test]
fn swiftlint_cannot_runs_over_the_folder() {
    let source = "func example(_ value: Any) {\n    let text = value as! String\n    print(text)\n}\n";
    if !cfg!(windows) {
        return engine_case(Case { engine: Engine::SwiftLint, name: "swiftlint", check: "force_cast", ext: "swift", source, config: None, excluded: false });
    }
    let repo = Repo::new("swiftlint");
    assert!(matches!(availability_in(Engine::SwiftLint, &repo.0, disk_ports::disk_ports()), Availability::NotAvailable { .. }));
    repo.write("inside.swift", source);
    let file = repo.rule("swiftlint", "force_cast", "paths = [\"*.swift\"]\n");
    let outcome = run(&file, &repo.0, &[]).outcome;
    assert!(matches!(outcome, RuleOutcome::NotAvailable { engine: Engine::SwiftLint, .. }), "{outcome:?}");
}
case!(ast_grep_narrow, AstGrep, "ast-grep", "names.yml", "js", "console.log(foo);\n", Some(("names.yml", "id: names\nlanguage: JavaScript\nmessage: matched name\nseverity: warning\nrule:\n  kind: identifier\n  regex: '^foo$'\n")), false);
case!(eslint_narrow, Eslint, "eslint", "no-var", "js", "var x = 1;\nconsole.log(x);\n", Some(("eslint.config.mjs", "export default [];\n")), false);
case!(rubocop_narrow, Rubocop, "rubocop", "Lint/UselessAssignment", "rb", "def sample\n  first = 1\n  nil\nend\n", None, false);
case!(mypy_cannot_runs_over_the_folder, Mypy, "mypy", "arg-type", "py", "def f(x: int) -> int:\n    return x\n\nf(\"s\")\n", None, false);
case!(gitleaks_narrow, Gitleaks, "gitleaks", "aws-access-token", "txt", concat!("aws_key = \"AKIA", "Q7Z2M4X6W3B6N5KD", "\"\n"), None, false);
case!(shellcheck_cannot_runs_over_the_folder, ShellCheck, "shellcheck", "SC2086", "sh", "#!/bin/sh\nname=$1\necho $name\n", None, false);
case!(yamllint_narrow, Yamllint, "yamllint", "truthy", "yaml", "key: yes\n", None, false);
case!(phpstan_cannot_runs_over_the_folder, Phpstan, "phpstan", "5", "php", "<?php\nstrlen([]);\n", Some(("phpstan.neon", "parameters:\n    level: 0\n")), false);
case!(pmd_narrow, Pmd, "pmd", "category/java/bestpractices.xml/UnusedPrivateField", "java", "class Foo {\n    private int unused;\n}\n", None, false);
case!(detekt_narrow, Detekt, "detekt", "MagicNumber", "kt", "package demo\n\nfun area(r: Double): Double {\n    return r * r * 3.14159\n}\n", None, false);
case!(dart_narrow, Dart, "dart", "unused_local_variable", "dart", "void main() {\n  var unused = 1;\n}\n", Some(("pubspec.yaml", "name: probe\nenvironment:\n  sdk: ^3.0.0\n")), false);
case!(clang_tidy_cannot_runs_over_the_folder, ClangTidy, "clang-tidy", "readability-braces-around-statements", "c", "int f(int a) { if (a) return 1; return 0; }\n", Some(("compile_flags.txt", "-std=c11\n")), false);
case!(markdownlint_narrow, Markdownlint, "markdownlint", "MD013", "md", "word word word word word word word word word word word word word word word word word word word words\n", None, false);
case!(actionlint_narrow, Actionlint, "actionlint", "expression", "yml", "name: CI\non: push\njobs:\n  build:\n    runs-on: ubuntu-latest\n    steps:\n      - run: echo \"${{ unknown.x }}\"\n", None, false);
case!(hadolint_narrow, Hadolint, "hadolint", "DL3006", "Dockerfile", "FROM ubuntu\n", None, false);
case!(vale_narrow, Vale, "vale", "Vale.Spelling", "md", "A sentense here.\n", Some((".vale.ini", "StylesPath = styles\n[*.md]\nBasedOnStyles = Vale\n")), false);
case!(stylelint_narrow, Stylelint, "stylelint", "color-no-invalid-hex", "css", "a { color: #fff1az; }\n", Some((".stylelintrc.json", r#"{"rules":{"color-no-invalid-hex":true}}"#)), false);
case!(sqlfluff_narrow, Sqlfluff, "sqlfluff", "LT01", "sql", "SELECT a  FROM t\n", Some((".sqlfluff", "[sqlfluff]\ndialect = ansi\n")), false);

#[test]
fn rubocop_excluded_named_file_fails_whole_and_narrowed_runs() {
    let repo = Repo::new("rubocop-excluded");
    assert_eq!(availability_in(Engine::Rubocop, &repo.0, disk_ports::disk_ports()), Availability::Available);
    repo.write(".rubocop.yml", "AllCops:\n  Exclude:\n    - excluded.rb\n");
    for path in ["inside.rb", "outside.rb", "excluded.rb"] {
        repo.write(path, "def sample\n  first = 1\n  nil\nend\n");
    }
    let file = repo.rule("rubocop", "Lint/UselessAssignment", "paths = [\"*.rb\"]\n");
    for paths in [&[][..], &[RelPath::new("inside.rb"), RelPath::new("excluded.rb")][..]] {
        let result = run(&file, &repo.0, paths);
        let RuleOutcome::Failed { stderr, .. } = result.outcome else {
            panic!("expected Failed for {paths:?}: {:?}", result.outcome);
        };
        assert!(stderr.contains("excluded.rb"), "{paths:?}: {stderr}");
    }
}

#[test]
fn eslint_lints_a_config_ignored_file_given_by_name_as_the_whole_run_does() {
    let repo = Repo::new("eslint-ignored");
    assert_eq!(availability_in(Engine::Eslint, &repo.0, disk_ports::disk_ports()), Availability::Available);
    repo.write("eslint.config.mjs", "export default [{ ignores: [\"ignored.js\"] }];\n");
    for path in ["inside.js", "ignored.js", "outside.js"] {
        repo.write(path, "var x = 1;\nconsole.log(x);\n");
    }
    let file = repo.rule("eslint", "no-var", "paths = [\"*.js\"]\n");
    assert_narrow(&file, &repo.0, &["inside.js", "ignored.js"], &["ignored.js", "inside.js"], "ignored.js", "outside.js", None);
}

#[test]
fn shared_ruff_rules_narrow_together() {
    let repo = Repo::new("ruff-shared");
    assert_eq!(availability_in(Engine::Ruff, &repo.0, disk_ports::disk_ports()), Availability::Available);
    let source = "import os\nvalue = None\nif value == None:\n    pass\n";
    repo.write("inside.py", source);
    repo.write("outside.py", source);
    let file = RuleFile::parse(
        "version = 1\n[[rule]]\nid = \"comparison\"\nengine = \"ruff\"\ncheck = \"E711\"\nfix = \"Fix it.\"\npaths = [\"*.py\"]\n\
         [[rule]]\nid = \"unused\"\nengine = \"ruff\"\ncheck = \"F401\"\nfix = \"Fix it.\"\npaths = [\"*.py\"]\n",
        &repo.0,
    ).unwrap();
    let whole = run_rules_versioned_at(&file, &repo.0, &[], None, disk_ports::disk_ports()).runs;
    let narrow = run_rules_versioned_at(&file, &repo.0, &[RelPath::new("inside.py")], None, disk_ports::disk_ports()).runs;
    assert_eq!(whole.len(), 2);
    assert_eq!(narrow.len(), 2);
    for (full, selected) in whole.iter().zip(&narrow) {
        let all = findings(full);
        assert!(all.iter().any(|hit| hit.path == RelPath::new("inside.py")), "{all:?}");
        assert!(all.iter().any(|hit| hit.path == RelPath::new("outside.py")), "{all:?}");
        let cut: Vec<_> = all.into_iter().filter(|hit| hit.path == RelPath::new("inside.py")).collect();
        assert_eq!(findings(selected), cut);
    }
    let carriers: Vec<_> = narrow.iter().filter(|run| run.raw_chars.is_some()).collect();
    assert_eq!(carriers.len(), 1);
    assert_eq!(carriers[0].files, Some(vec![RelPath::new("inside.py"), RelPath::new("outside.py")]));
}

#[test]
fn gitleaks_narrow_uses_folder_custom_rule() {
    let repo = Repo::new("gitleaks-custom");
    assert_eq!(availability_in(Engine::Gitleaks, &repo.0, disk_ports::disk_ports()), Availability::Available);
    repo.write(".gitleaks.toml", "[extend]\nuseDefault = true\n[[rules]]\nid = \"cctao-test-token\"\nregex = '''TMTEST[0-9]{12}'''\n");
    repo.write("inside/secret.txt", "token = \"TMTEST735946208115\"\n");
    repo.write("outside.txt", "token = \"TMTEST735946208115\"\n");
    let file = repo.rule("gitleaks", "cctao-test-token", "paths = [\"**/*.txt\"]\n");
    assert_narrow(&file, &repo.0, &["inside"], &["inside/secret.txt"], "inside/secret.txt", "outside.txt", None);
}

#[test]
fn gitleaks_subfolder_ignore_does_not_hide_findings() {
    let repo = Repo::new("gitleaks-ignore");
    assert_eq!(availability_in(Engine::Gitleaks, &repo.0, disk_ports::disk_ports()), Availability::Available);
    repo.write("inside/.gitleaksignore", "secret.txt:aws-access-token:1\n");
    repo.write("inside/secret.txt", concat!("aws_key = \"AKIA", "Q7Z2M4X6W3B6N5KD", "\"\n"));
    repo.write("outside.txt", concat!("aws_key = \"AKIA", "Q7Z2M4X6W3B6N5KD", "\"\n"));
    let file = repo.rule("gitleaks", "aws-access-token", "paths = [\"**/*.txt\"]\n");
    assert_narrow(&file, &repo.0, &["inside"], &["inside/secret.txt", "outside.txt"], "inside/secret.txt", "outside.txt", None);
}

#[test]
fn golangci_folder_without_go_files_is_not_applicable() {
    let repo = Repo::new("golangci-no-files");
    assert_eq!(availability_in(Engine::GolangciLint, &repo.0, disk_ports::disk_ports()), Availability::Available);
    repo.write("go.mod", "module example.com/narrow\n\ngo 1.27\n");
    repo.write("outside.go", "package sample\n");
    repo.write("inside/readme.txt", "no Go files\n");
    let file = repo.rule("golangci-lint", "staticcheck", "");
    let result = run(&file, &repo.0, &[RelPath::new("inside")]);
    assert_eq!(result.outcome, RuleOutcome::Findings(vec![]));
    assert_eq!(result.no_files.as_deref(), Some("no file of the rule under the paths given"));
    assert_eq!(result.files, Some(vec![]));
    assert_eq!(result.raw_chars, None);
}

#[test]
fn clippy_narrows_by_package() {
    let repo = Repo::new("clippy");
    assert_eq!(availability_in(Engine::Clippy, &repo.0, disk_ports::disk_ports()), Availability::Available);
    repo.write("Cargo.toml", "[workspace]\nmembers = [\"one\", \"two\"]\nresolver = \"2\"\n");
    repo.write(".cargo/config.toml", "[net]\noffline = true\n");
    for name in ["one", "two"] {
        repo.write(&format!("{name}/Cargo.toml"), &format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"));
        repo.write(&format!("{name}/src/lib.rs"), "pub fn compare(value: bool) -> bool { value == true }\n");
    }
    repo.write("one/src/other.rs", "pub fn other() {}\n");
    let file = repo.rule("clippy", "clippy::bool_comparison", "");
    assert_narrow(&file, &repo.0, &["one/src/lib.rs"], &["one/src/lib.rs", "one/src/other.rs"], "one/src/lib.rs", "two/src/lib.rs", None);
}

fn root_package_workspace(name: &str) -> Repo {
    let repo = Repo::new(name);
    assert_eq!(availability_in(Engine::Clippy, &repo.0, disk_ports::disk_ports()), Availability::Available);
    repo.write("Cargo.toml", "[package]\nname = \"top\"\nversion = \"0.1.0\"\nedition = \"2021\"\n[workspace]\nmembers = [\"m\"]\nresolver = \"2\"\n");
    repo.write(".cargo/config.toml", "[net]\noffline = true\n");
    repo.write("m/Cargo.toml", "[package]\nname = \"m\"\nversion = \"0.1.0\"\nedition = \"2021\"\n");
    for path in ["src/lib.rs", "m/src/lib.rs"] {
        repo.write(path, "pub fn compare(value: bool) -> bool { value == true }\n");
    }
    repo
}

fn clippy_keeps_default_members(name: &str, only: &[&str], no_files: bool) {
    let repo = root_package_workspace(name);
    let file = repo.rule("clippy", "clippy::bool_comparison", "");
    let whole = findings(&run(&file, &repo.0, &[]));
    assert!(whole.iter().any(|hit| hit.path == RelPath::new("src/lib.rs")), "{whole:?}");
    assert!(!whole.iter().any(|hit| hit.path == RelPath::new("m/src/lib.rs")), "{whole:?}");
    let paths: Vec<_> = only.iter().map(|path| RelPath::new(path)).collect();
    let cut: Vec<_> = whole.into_iter().filter(|hit| paths.contains(&hit.path)).collect();
    let narrowed = run(&file, &repo.0, &paths);
    assert_eq!(findings(&narrowed), cut, "narrowed findings");
    if no_files {
        assert_eq!(narrowed.outcome, RuleOutcome::Findings(vec![]));
        assert_eq!(narrowed.no_files.as_deref(), Some("no file of the rule under the paths given"));
        assert_eq!(narrowed.raw_chars, None);
        assert_eq!(narrowed.files, Some(vec![]));
    }
}

macro_rules! default_members_case {
    ($name:ident, $only:expr, $no_files:expr) => {
        #[test]
        fn $name() { clippy_keeps_default_members(stringify!($name), $only, $no_files); }
    };
}

default_members_case!(clippy_path_in_a_non_default_member_is_not_applicable, &["m/src/lib.rs"], true);
default_members_case!(clippy_paths_in_default_and_non_default_members, &["src/lib.rs", "m/src/lib.rs"], false);

#[test]
fn clippy_member_folder_as_cargo_root() {
    let repo = root_package_workspace("clippy-member-root");
    let file = RuleFile::parse("version = 1\n[[rule]]\nid = \"test\"\nengine = \"clippy\"\ncheck = \"clippy::bool_comparison\"\nfix = \"Fix it.\"\n", &repo.0.join("m")).unwrap();
    let whole = findings(&run(&file, &repo.0, &[]));
    assert!(whole.iter().any(|hit| hit.path == RelPath::new("src/lib.rs")), "{whole:?}");
    let cut: Vec<_> = whole.into_iter().filter(|hit| hit.path == RelPath::new("src/lib.rs")).collect();
    let narrowed = run(&file, &repo.0, &[RelPath::new("src/lib.rs")]);
    assert_eq!(findings(&narrowed), cut, "narrowed findings");
}

fn ruff_config_include(name: &str, only: &str) {
    let repo = Repo::new(name);
    assert_eq!(availability_in(Engine::Ruff, &repo.0, disk_ports::disk_ports()), Availability::Available);
    repo.write("ruff.toml", "include = [\"inside/kept.py\", \"outside.py\"]\n");
    for path in ["inside/kept.py", "inside/skipped.py", "outside.py"] {
        repo.write(path, "value = None\nif value == None:\n    pass\n");
    }
    let file = repo.rule("ruff", "E711", "paths = [\"**/*.py\"]\n");
    let whole = findings(&run(&file, &repo.0, &[]));
    for path in ["inside/kept.py", "outside.py"] {
        assert!(whole.iter().any(|hit| hit.path == RelPath::new(path)), "{path}: {whole:?}");
    }
    assert!(!whole.iter().any(|hit| hit.path == RelPath::new("inside/skipped.py")), "{whole:?}");
    let path = RelPath::new(only);
    let cut: Vec<_> = whole.into_iter().filter(|hit| hit.path == path).collect();
    let narrowed = run(&file, &repo.0, &[path]);
    assert_eq!(findings(&narrowed), cut, "narrowed findings");
}

macro_rules! ruff_include_case {
    ($name:ident, $path:literal) => {
        #[test]
        fn $name() { ruff_config_include(stringify!($name), $path); }
    };
}

ruff_include_case!(ruff_named_file_outside_include_is_left_out, "inside/skipped.py");
ruff_include_case!(ruff_named_file_inside_include_is_checked, "inside/kept.py");

#[test]
fn golangci_narrows_by_package() {
    let repo = Repo::new("golangci");
    assert_eq!(availability_in(Engine::GolangciLint, &repo.0, disk_ports::disk_ports()), Availability::Available);
    repo.write("go.mod", "module example.com/narrow\n\ngo 1.27\n");
    for name in ["one", "two"] {
        repo.write(&format!("{name}/main.go"), "package sample\nimport \"strings\"\nfunc Title(s string) string { return strings.Title(s) }\n");
    }
    repo.write("one/other.go", "package sample\nfunc Other() {}\n");
    let file = repo.rule("golangci-lint", "staticcheck", "");
    assert_narrow(&file, &repo.0, &["one/main.go"], &["one/main.go", "one/other.go"], "one/main.go", "two/main.go", None);
}

#[test]
fn pylint_duplicate_code_runs_over_the_folder() {
    let repo = Repo::new("pylint-duplicate");
    assert_eq!(availability_in(Engine::Pylint, &repo.0, disk_ports::disk_ports()), Availability::Available);
    let source = "def example(a):\n    a += 1\n    a += 2\n    a += 3\n    a += 4\n    a += 5\n    a += 6\n    a += 7\n    a += 8\n    a += 9\n    a += 10\n    a += 11\n    return a\n";
    repo.write("a.py", source);
    repo.write("b.py", source);
    let file = repo.rule("pylint", "R0801", "paths = [\"*.py\"]\n");
    let whole = findings(&run(&file, &repo.0, &[]));
    assert!(whole.iter().any(|hit| hit.path == RelPath::new("b.py")), "{whole:?}");
    let narrow = run(&file, &repo.0, &[RelPath::new("b.py")]);
    assert_eq!(findings(&narrow), whole.into_iter().filter(|hit| hit.path == RelPath::new("b.py")).collect::<Vec<_>>());
    assert_eq!(narrow.files, Some(vec![RelPath::new("a.py"), RelPath::new("b.py")]));
}

#[test]
fn base_run_lists_only_base_files_under_the_path() {
    let repo = Repo::new("base");
    assert_eq!(availability_in(Engine::Ruff, &repo.0, disk_ports::disk_ports()), Availability::Available);
    git::git(&repo.0, &["config", "user.email", "fixture@example.invalid"], b"");
    git::git(&repo.0, &["config", "user.name", "Fixture"], b"");
    repo.write("inside/a.py", "value = None\nif value == None: pass\n");
    repo.write("inside/b.py", "value = 1\n");
    repo.write("outside.py", "value = None\nif value == None: pass\n");
    git::git(&repo.0, &["add", "."], b"");
    git::git(&repo.0, &["commit", "-qm", "base"], b"");
    let base = String::from_utf8(git::git(&repo.0, &["rev-parse", "HEAD"], b"")).unwrap();
    repo.write("inside/a.py", "value = None\n");
    repo.write("inside/c.py", "value = 1\n");
    git::git(&repo.0, &["add", "."], b"");
    git::git(&repo.0, &["commit", "-qm", "head"], b"");
    let file = repo.rule("ruff", "E711", "paths = [\"**/*.py\"]\n");
    let result = run_rules_at_base(&file, &repo.0, &[RelPath::new("inside/a.py")], base.trim(), &["test".into()], disk_ports::disk_ports(), &mut std::io::sink());
    assert_eq!(result.runs.len(), 1);
    let hits = findings(&result.runs[0]);
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].path, RelPath::new("inside/a.py"));
    assert_eq!(result.runs[0].files, Some(vec![RelPath::new("inside/a.py"), RelPath::new("inside/b.py")]));
}

#[test]
fn sparse_absent_tracked_file_is_skipped_mixed_and_alone() {
    let repo = Repo::new("sparse-absent");
    assert_eq!(availability_in(Engine::Ruff, &repo.0, disk_ports::disk_ports()), Availability::Available);
    git::git(&repo.0, &["config", "user.email", "fixture@example.invalid"], b"");
    git::git(&repo.0, &["config", "user.name", "Fixture"], b"");
    repo.write("src/in/example.py", "value = None\nif value is None:\n    pass\n");
    repo.write("src/in/gone.py", "value = None\nif value == None:\n    pass\n");
    repo.write("other/example.py", "value = None\nif value == None:\n    pass\n");
    repo.write(".gitignore", "other/ignored.py\n");
    git::git(&repo.0, &["add", "."], b"");
    git::git(&repo.0, &["commit", "-qm", "base"], b"");
    let base = String::from_utf8(git::git(&repo.0, &["rev-parse", "HEAD"], b"")).unwrap();
    git::git(&repo.0, &["sparse-checkout", "init", "--cone"], b"");
    git::git(&repo.0, &["sparse-checkout", "set", "src/in"], b"");
    assert!(!repo.0.join("other/example.py").exists());
    fs::remove_file(repo.0.join("src/in/gone.py")).unwrap();
    repo.write("other/ignored.py", "value = None\nif value == None:\n    pass\n");
    let file = repo.rule("ruff", "E711", "");
    let entry = |path: &str, why: &str| engines::Skipped {
        rule: "test".into(), engine: Engine::Ruff, path: RelPath::new(path), why: why.into(),
    };
    let sparse = entry("other/example.py", "git marks it skip-worktree; no engine was given it");
    let missing = entry("src/in/gone.py", "tracked but not in the working tree; no engine was given it");
    let only = [RelPath::new("other/example.py")];
    let mixed = run(&file, &repo.0, &[RelPath::new("src/in/example.py"), RelPath::new("src/in/gone.py"), only[0].clone()]);
    assert!(findings(&mixed).is_empty());
    assert_eq!(mixed.skipped, vec![sparse.clone(), missing]);
    assert_eq!(mixed.files, Some(vec![RelPath::new("src/in/example.py")]));
    let alone = run(&file, &repo.0, &only);
    assert_eq!(alone.skipped, vec![sparse.clone()]);
    assert_eq!(alone.no_files.as_deref(), Some("no file of the rule under the paths given"));
    assert_eq!(alone.outcome, RuleOutcome::Findings(vec![]));
    let scoped = run(&repo.rule("ruff", "E711", "paths = [\"src/**\"]\n"), &repo.0, &only);
    assert!(scoped.skipped.is_empty());
    assert_eq!(scoped.no_files.as_deref(), Some("no file of the rule under the paths given"));
    assert!(run(&file, &repo.0, &[]).skipped.is_empty());
    let head = run_rules_versioned_at(&file, &repo.0, &only, Some(base.trim()), cargo_isolated::cargo_isolated(disk_ports::disk_ports(), &repo.0));
    assert_eq!(head.runs.len(), 1);
    assert_eq!(head.runs[0].skipped, vec![sparse]);
    let at_base = run_rules_at_base(&file, &repo.0, &only, base.trim(), &["test".to_string()], disk_ports::disk_ports(), &mut Vec::new());
    assert_eq!(at_base.runs.len(), 1);
    assert!(at_base.runs.iter().all(|run| run.skipped.is_empty()));
}
