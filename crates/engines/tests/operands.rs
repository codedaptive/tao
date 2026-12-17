// codechi:test rit
use std::fs;
use std::path::PathBuf;

use engines::{availability_in, run_rules_versioned_at, Availability};
use rules::{Engine, RelPath, RuleFile, RuleOutcome};

#[path = "support/git.rs"]
mod git;

struct Repo(PathBuf);

impl Repo {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("engines-operands-{}-{name}", std::process::id()));
        fs::create_dir(&path).unwrap();
        let repo = Self(fs::canonicalize(path).unwrap());
        git::git(&repo.0, &["init", "-q"], b"");
        repo
    }

    fn write(&self, path: &str, content: &str) {
        let path = self.0.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }
}

impl Drop for Repo {
    fn drop(&mut self) { fs::remove_dir_all(&self.0).unwrap(); }
}

struct Case {
    engine: Engine,
    name: &'static str,
    check: &'static str,
    ext: &'static str,
    source: &'static str,
    config: Option<(&'static str, &'static str)>,
    /// `-x.<ext>` and `inside.<ext>` at the top beside the `--fix` folder; without them ruff is given the `--fix`
    /// folder itself (ruff is given the folders holding the paths, and `.` would hold `--fix`).
    top_files: bool,
}

fn engine_case(case: Case) {
    // Two ruff cases run at once: the folder name keeps them apart.
    let repo = Repo::new(&if case.top_files { case.name.to_string() } else { format!("{}-fix", case.name) });
    let mut paths = vec![format!("--fix/inside.{}", case.ext)];
    if case.top_files { paths.extend([format!("-x.{}", case.ext), format!("inside.{}", case.ext)]); }
    for path in &paths { repo.write(path, case.source); }
    if let Some((path, contents)) = case.config { repo.write(path, contents); }
    if case.engine == Engine::Vale { repo.write("styles/.keep", ""); }
    let before: Vec<_> = paths.iter().map(|path| fs::read(repo.0.join(path)).unwrap()).collect();
    let file = RuleFile::parse(&format!(
        "version = 1\n[[rule]]\nid = \"test\"\nengine = \"{}\"\ncheck = \"{}\"\nfix = \"Fix it.\"\npaths = [\"**/*.{}\"]\n",
        case.name, case.check, case.ext
    ), &repo.0).unwrap();
    let only: Vec<_> = std::iter::once(RelPath::new("--fix"))
        .chain(paths[1..].iter().map(|path| RelPath::new(path)))
        .collect();
    let available = availability_in(case.engine, &repo.0);
    let mut runs = run_rules_versioned_at(&file, &repo.0, &only, None).runs;
    assert_eq!(runs.len(), 1);
    let outcome = runs.remove(0).outcome;
    for (path, original) in paths.iter().zip(before) {
        assert_eq!(fs::read(repo.0.join(path)).unwrap(), original, "file changed: {path}");
    }
    if available != Availability::Available {
        assert!(matches!(outcome, RuleOutcome::NotAvailable { .. }), "expected NotAvailable: {outcome:?}");
        return;
    }
    let RuleOutcome::Findings(hits) = outcome else { panic!("expected findings: {outcome:?}") };
    for path in &paths {
        assert!(hits.iter().any(|hit| hit.path == RelPath::new(path)), "missing {path}: {hits:?}");
    }
}

macro_rules! case {
    ($test:ident, $engine:ident, $name:literal, $check:literal, $ext:literal, $source:expr, $config:expr) => {
        #[test]
        fn $test() {
            engine_case(Case { engine: Engine::$engine, name: $name, check: $check, ext: $ext, source: $source, config: $config, top_files: true });
        }
    };
}

#[test]
fn ruff_fix_folder_leaves_files_unchanged() {
    engine_case(Case {
        engine: Engine::Ruff, name: "ruff", check: "F401", ext: "py",
        source: "import os\n", config: None, top_files: false,
    });
}

case!(ruff_operands, Ruff, "ruff", "E711", "py", "value = None\nif value == None:\n    pass\n", Some(("ruff.toml", "exclude = [\"excluded.py\"]\n")));
case!(pylint_operands, Pylint, "pylint", "C0121", "py", "value = None\nif value == None:\n    pass\n", None);
case!(rubocop_operands, Rubocop, "rubocop", "Lint/UselessAssignment", "rb", "def sample\n  first = 1\n  nil\nend\n", None);
case!(eslint_operands, Eslint, "eslint", "no-var", "js", "var x = 1;\nconsole.log(x);\n", Some(("eslint.config.mjs", "export default [];\n")));
case!(ast_grep_operands, AstGrep, "ast-grep", "names.yml", "js", "console.log(foo);\n", Some(("names.yml", "id: names\nlanguage: JavaScript\nmessage: matched name\nseverity: warning\nrule:\n  kind: identifier\n  regex: '^foo$'\n")));
case!(dart_operands, Dart, "dart", "unused_local_variable", "dart", "void main() {\n  var unused = 1;\n}\n", Some(("pubspec.yaml", "name: probe\nenvironment:\n  sdk: ^3.0.0\n")));
case!(gitleaks_operands, Gitleaks, "gitleaks", "aws-access-token", "txt", concat!("aws_key = \"AKIA", "Q7Z2M4X6W3B6N5KD", "\"\n"), None);
case!(vale_operands, Vale, "vale", "Vale.Spelling", "md", "A sentense here.\n", Some((".vale.ini", "StylesPath = styles\n[*.md]\nBasedOnStyles = Vale\n")));
case!(detekt_operands, Detekt, "detekt", "MagicNumber", "kt", "package demo\n\nfun area(r: Double): Double {\n    return r * r * 3.14159\n}\n", None);
