// codechi:test zit
#[path = "support/disk_ports.rs"]
mod disk_ports;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use engines::run_rules_at_base;
use rules::{RelPath, RuleFile, RuleOutcome};

#[path = "support/git.rs"]
mod git_support;
#[path = "support/read_rule_file.rs"]
mod read_rule_file;

static NEXT: AtomicUsize = AtomicUsize::new(0);

struct Fixture {
    root: PathBuf,
    repo: PathBuf,
    base: String,
}

impl Fixture {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "engines-base-test-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        let repo = root.join("repo");
        let nested = root.join("nested-source");
        fs::create_dir(&repo).unwrap();
        fs::create_dir(&nested).unwrap();
        for dir in [&repo, &nested] {
            git_support::git(dir, &["init", "-q"], b"");
            git_support::git(dir, &["config", "user.email", "fixture@example.invalid"], b"");
            git_support::git(dir, &["config", "user.name", "Fixture"], b"");
        }
        fs::write(nested.join("marker"), "nested whole\n").unwrap();
        git_support::git(&nested, &["add", "marker"], b"");
        git_support::git(&nested, &["commit", "-qm", "nested"], b"");
        git_support::git(&repo, &["-c", "protocol.file.allow=always", "submodule", "add", "-q", nested.to_str().unwrap(), "nested"], b"");
        fs::write(repo.join(".gitignore"), "node_modules/\ncache/\nignored.dat\n").unwrap();
        fs::write(repo.join("old.js"), "base content\n").unwrap();
        fs::write(repo.join("outside.js"), "outside\n").unwrap();
        fs::write(repo.join("legacy"), "base legacy\n").unwrap();
        git_support::git(&repo, &["add", "."], b"");
        git_support::git(&repo, &["commit", "-qm", "base"], b"");
        let base = String::from_utf8(git_support::git(&repo, &["rev-parse", "HEAD"], b"")).unwrap().trim().to_owned();
        git_support::git(&repo, &["rm", "-q", "legacy"], b"");
        fs::write(repo.join("legacy"), "head legacy\n").unwrap();
        fs::write(repo.join(".gitignore"), "node_modules/\ncache/\nignored.dat\nlegacy\n").unwrap();
        fs::write(repo.join("old.js"), "head content\n").unwrap();
        fs::write(repo.join("added.js"), "added\n").unwrap();
        fs::create_dir(repo.join("cache")).unwrap();
        fs::write(repo.join("cache/marker"), "cache whole\n").unwrap();
        fs::write(repo.join("ignored.dat"), "file whole\n").unwrap();
        fs::create_dir_all(repo.join("node_modules/.bin")).unwrap();
        git_support::git(&repo, &["add", "."], b"");
        git_support::git(&repo, &["commit", "-qm", "head"], b"");
        Self { root, repo, base }
    }

    fn run(&self, only: &[RelPath]) -> engines::CheckedRules {
        let file = RuleFile::parse(
            "version = 1\n[[rule]]\nid = \"lint\"\nengine = \"eslint\"\ncheck = \"no-var\"\nfix = \"Use let.\"\n",
            &self.repo,
        ).unwrap();
        run_rules_at_base(&file, &self.repo, only, &self.base, &["lint".into()], disk_ports::disk_ports(), &mut std::io::sink())
    }
}

impl Drop for Fixture {
    fn drop(&mut self) { fs::remove_dir_all(&self.root).unwrap(); }
}

#[cfg(unix)]
fn install_eslint(fixture: &Fixture) {
    use std::os::unix::fs::PermissionsExt;
    let program = fixture.repo.join("node_modules/.bin/eslint");
    let log = fixture.root.join("observation");
    let script = format!(r##"#!/bin/sh
if [ "$1" = "--version" ]; then echo v10.15.0; exit 0; fi
{{
  pwd -P
  cat old.js
  if [ -e added.js ]; then echo added; else echo absent; fi
  for p in node_modules cache nested legacy; do
    if [ -L "$p" ]; then echo link; else echo ordinary; fi
  done
  (cd node_modules && pwd -P)
  (cd cache && pwd -P)
  (cd nested && pwd -P)
  cat legacy
}} > '{}'
printf '['
sep=''
for p in old.js outside.js; do
  if [ -f "$p" ]; then
    printf '%s{{"filePath":"%s","messages":[{{"ruleId":"no-var","message":"hit","line":1,"column":1}}],"suppressedMessages":[]}}' "$sep" "$p"
    sep=,
  fi
done
printf ']\n'
"##, log.display());
    fs::write(&program, script).unwrap();
    fs::set_permissions(program, fs::Permissions::from_mode(0o755)).unwrap();
}

#[cfg(unix)]
#[test]
fn base_copy_links_environment_runs_eslint_and_cleans_up() {
    let fixture = Fixture::new();
    install_eslint(&fixture);
    let result = fixture.run(&[]);
    assert_eq!(result.runs.len(), 1);
    let RuleOutcome::Findings(findings) = &result.runs[0].outcome else { panic!("{:?}", result.runs[0].outcome) };
    assert_eq!(findings.len(), 2);
    let observed = fs::read_to_string(fixture.root.join("observation")).unwrap();
    let lines: Vec<_> = observed.lines().collect();
    assert_eq!(lines.len(), 11, "{observed}");
    let copy = Path::new(lines[0]);
    assert_ne!(copy, fixture.repo);
    assert_eq!(copy.file_name().unwrap(), "base");
    let owned = copy.parent().unwrap();
    assert!(owned.file_name().unwrap().to_string_lossy().starts_with("cctao-base-"));
    assert_eq!(owned.parent(), Some(std::env::temp_dir().canonicalize().unwrap().as_path()));
    assert!(!owned.exists());
    assert_eq!(&lines[1..7], &["base content", "absent", "link", "link", "link", "ordinary"]);
    assert_eq!(Path::new(lines[7]), fs::canonicalize(fixture.repo.join("node_modules")).unwrap());
    assert_eq!(Path::new(lines[8]), fs::canonicalize(fixture.repo.join("cache")).unwrap());
    assert_eq!(Path::new(lines[9]), fs::canonicalize(fixture.repo.join("nested")).unwrap());
    assert_eq!(lines[10], "base legacy");
    assert!(!copy.exists());
    assert_eq!(fs::read_to_string(fixture.repo.join("cache/marker")).unwrap(), "cache whole\n");
    assert_eq!(fs::read_to_string(fixture.repo.join("nested/marker")).unwrap(), "nested whole\n");
    assert!(fixture.repo.join("node_modules/.bin/eslint").is_file());
}

#[cfg(unix)]
#[test]
fn missing_nested_repository_is_not_linked_in_the_base_copy() {
    let fixture = Fixture::new();
    fs::remove_dir_all(fixture.repo.join("nested")).unwrap();
    install_eslint(&fixture);
    let result = fixture.run(&[]);
    assert_eq!(result.runs.len(), 1);
    assert!(matches!(&result.runs[0].outcome, RuleOutcome::Findings(_)), "{:?}", result.runs[0].outcome);
    let observed = fs::read_to_string(fixture.root.join("observation")).unwrap();
    assert_eq!(observed.lines().nth(5), Some("ordinary"), "{observed}");
}

#[cfg(windows)]
#[test]
fn windows_missing_nested_repository_is_not_linked_in_the_base_copy() {
    let fixture = Fixture::new();
    fs::remove_dir_all(fixture.repo.join("nested")).unwrap();
    let log = fixture.root.join("observation");
    let program = fixture.repo.join("node_modules/.bin/eslint.cmd");
    fs::write(program, format!(concat!(
        "@echo off\r\nif \"%1\"==\"--version\" (echo v10.15.0 & exit /b 0)\r\n",
        "(fsutil reparsepoint query nested >nul 2>&1 && (echo link) || (echo ordinary)) >>\"{}\"\r\necho []\r\n"
    ), log.display())).unwrap();
    let result = fixture.run(&[]);
    assert_eq!(result.runs.len(), 1);
    assert!(matches!(&result.runs[0].outcome, RuleOutcome::Findings(_)), "{:?}", result.runs[0].outcome);
    let observed = fs::read_to_string(log).unwrap();
    assert_eq!(observed.lines().collect::<Vec<_>>(), ["ordinary"]);
}

#[cfg(unix)]
#[test]
fn renamed_file_is_kept_under_its_base_path_when_only_covers_its_new_path() {
    let fixture = Fixture::new();
    fs::create_dir(fixture.repo.join("src")).unwrap();
    fs::write(fixture.repo.join("old.js"), "base content\n").unwrap();
    git_support::git(&fixture.repo, &["mv", "old.js", "src/new.js"], b"");
    git_support::git(&fixture.repo, &["add", "src/new.js"], b"");
    git_support::git(&fixture.repo, &["commit", "-qm", "rename"], b"");
    install_eslint(&fixture);
    let result = fixture.run(&[RelPath::new("src")]);
    assert_eq!(result.runs.len(), 1);
    let RuleOutcome::Findings(findings) = &result.runs[0].outcome else { panic!("{:?}", result.runs[0].outcome) };
    assert_eq!(findings.iter().map(|finding| finding.path.clone()).collect::<Vec<_>>(), vec![RelPath::new("old.js")]);
}

#[cfg(unix)]
mod compile_db_tests {
    use super::*;
    use std::os::unix::fs::symlink;
    use engines::{availability_in, Availability};
    use rules::Engine;

    struct CRepo {
        holder: PathBuf,
        root: PathBuf,
        base: String,
    }

    impl CRepo {
        fn new() -> Self {
            let holder = std::env::temp_dir().join(format!(
                "engines-base-c-test-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&holder).unwrap();
            let root = holder.join("repo");
            fs::create_dir(&root).unwrap();
            let mut repo = Self { holder, root, base: String::new() };
            git_support::git(&repo.root, &["init", "-q"], b"");
            git_support::git(&repo.root, &["config", "user.email", "fixture@example.invalid"], b"");
            git_support::git(&repo.root, &["config", "user.name", "Fixture"], b"");
            fs::create_dir(repo.root.join("inc")).unwrap();
            fs::create_dir(repo.root.join("src")).unwrap();
            fs::write(repo.root.join(".gitignore"), "build/\ncompile_commands.json\n").unwrap();
            fs::write(repo.root.join("inc/h.h"), "#define H 1\n").unwrap();
            fs::write(repo.root.join("src/a.c"), "#include \"h.h\"\nint f(int a) { if (a) return H; return 0; }\n").unwrap();
            fs::write(repo.root.join("tao.toml"), "version = 1\n[[rule]]\nid = \"braces\"\nengine = \"clang-tidy\"\ncheck = \"readability-braces-around-statements\"\nkind = \"quality\"\nseverity = \"warning\"\nfix = \"Add braces around the statement.\"\n").unwrap();
            git_support::git(&repo.root, &["add", "."], b"");
            git_support::git(&repo.root, &["commit", "-qm", "base"], b"");
            repo.base = String::from_utf8(git_support::git(&repo.root, &["rev-parse", "HEAD"], b""))
                .unwrap().trim().to_owned();
            repo
        }

        fn run(&self) -> engines::CheckedRules {
            let repo = fs::canonicalize(&self.root).unwrap();
            let file = read_rule_file::read_rule_file(&repo.join("tao.toml")).unwrap();
            run_rules_at_base(&file, &repo, &[], &self.base, &["braces".into()], disk_ports::disk_ports(), &mut std::io::sink())
        }
    }

    impl Drop for CRepo {
        fn drop(&mut self) { fs::remove_dir_all(&self.holder).unwrap(); }
    }

    #[test]
    fn compile_database_is_rewritten_so_the_base_run_reads_the_base_header() {
        let repo = CRepo::new();
        fs::write(repo.root.join("inc/h.h"), "#define G 1\n").unwrap();
        git_support::git(&repo.root, &["add", "inc/h.h"], b"");
        git_support::git(&repo.root, &["commit", "-qm", "head"], b"");
        fs::create_dir(repo.root.join("build")).unwrap();
        let source = repo.root.join("src/a.c");
        let database = serde_json::json!([{
            "directory": repo.root.join("build"),
            "file": source,
            "arguments": ["clang", "-I../inc", "-c", source]
        }]).to_string().into_bytes();
        fs::write(repo.root.join("build/compile_commands.json"), &database).unwrap();
        symlink("build/compile_commands.json", repo.root.join("compile_commands.json")).unwrap();

        assert_eq!(availability_in(Engine::ClangTidy, &repo.root, disk_ports::disk_ports()), Availability::Available, "ClangTidy");
        let result = repo.run();
        assert_eq!(fs::read(repo.root.join("build/compile_commands.json")).unwrap(), database);
        assert!(fs::symlink_metadata(repo.root.join("compile_commands.json")).unwrap().file_type().is_symlink());
        assert_eq!(fs::read_link(repo.root.join("compile_commands.json")).unwrap(), Path::new("build/compile_commands.json"));
        assert_eq!(result.runs.len(), 1, "{:?}", result.runs);
        let outcome = &result.runs[0].outcome;
        let RuleOutcome::Findings(findings) = outcome else { panic!("{outcome:?}") };
        assert_eq!(findings.len(), 1, "{outcome:?}");
        assert_eq!(findings[0].path, RelPath::new("src/a.c"));
        assert_eq!(findings[0].line(), Some(2));
        assert_eq!(findings[0].what, "statement should be inside braces");
    }

    #[test]
    fn an_unreadable_compile_database_fails_every_rule() {
        let repo = CRepo::new();
        fs::write(repo.root.join("compile_commands.json"), "not json").unwrap();
        let result = repo.run();
        assert_eq!(result.runs.len(), 1, "{:?}", result.runs);
        let outcome = &result.runs[0].outcome;
        assert!(matches!(outcome, RuleOutcome::Failed { code: None, stderr, .. }
            if stderr.starts_with("cannot rewrite compile_commands.json into the base copy: ")), "{outcome:?}");
    }
}

#[cfg(windows)]
#[test]
fn windows_base_links_are_a_junction_and_a_hard_link_and_the_copy_is_removed() {
    let fixture = Fixture::new();
    let log = fixture.root.join("observation");
    let links = fixture.root.join("hardlinks");
    let program = fixture.repo.join("node_modules/.bin/eslint.cmd");
    fs::write(program, format!(
        "@echo off\r\nif \"%1\"==\"--version\" (echo v10.15.0 & exit /b 0)\r\necho %CD%>\"{}\"\r\npowershell -NoProfile -Command \"(Get-Item -Force 'cache').LinkType\" >>\"{}\"\r\nfsutil hardlink list ignored.dat >\"{}\"\r\necho []\r\n",
        log.display(), log.display(), links.display()
    )).unwrap();
    let result = fixture.run(&[]);
    assert_eq!(result.runs.len(), 1);
    assert!(matches!(&result.runs[0].outcome, RuleOutcome::Findings(_)), "{:?}", result.runs[0].outcome);
    let observed = fs::read_to_string(log).unwrap();
    let lines: Vec<_> = observed.lines().collect();
    assert_eq!(lines.len(), 2, "{observed}");
    assert_eq!(lines[1].trim(), "Junction");
    let copy = Path::new(lines[0].trim());
    let hardlinks = fs::read_to_string(links).unwrap().to_lowercase();
    for path in [copy.join("ignored.dat"), fixture.repo.join("ignored.dat")] {
        let path = path.to_string_lossy().to_lowercase();
        assert!(hardlinks.contains(&path[2..]), "{hardlinks}");
    }
    assert!(!copy.exists());
    assert_eq!(fs::read_to_string(fixture.repo.join("cache/marker")).unwrap(), "cache whole\n");
    assert_eq!(fs::read_to_string(fixture.repo.join("ignored.dat")).unwrap(), "file whole\n");
}

#[test]
fn base_lookup_failures_stop_every_selected_rule() {
    let fixture = Fixture::new();
    let repo = fixture.repo.canonicalize().unwrap();
    let outside = fixture.root.canonicalize().unwrap();
    let missing = repo.join("missing-rules");
    let absent = outside.join("missing-repo");
    let ids = [String::from("first"), String::from("second")];
    for (folder, checkout, token) in [
        (&missing, &repo, "missing-rules"),
        (&repo, &absent, "missing-repo"),
        (&outside, &repo, "not in the repository"),
        (&outside, &outside, "not a working copy"),
        (&repo, &repo, "unknown-base"),
    ] {
        let file = RuleFile::parse(r#"version = 1
[[rule]]
id = "first"
engine = "eslint"
check = "no-var"
fix = "Use let."
[[rule]]
id = "second"
engine = "eslint"
check = "eqeqeq"
fix = "Use strict equality."
"#, folder).unwrap();
        let checked = run_rules_at_base(&file, checkout, &[], "unknown-base", &ids, disk_ports::disk_ports(), &mut std::io::sink());
        assert_eq!(checked.runs.len(), 2, "{token}");
        for (run, id) in checked.runs.iter().zip(&ids) {
            assert!(matches!(&run.outcome, RuleOutcome::Failed { rule, code: None, stderr, .. }
                if rule == id && stderr.contains(token)), "{token}: {:?}", run.outcome);
        }
    }
}

#[test]
fn absent_base_folder_settles_known_rules_before_unknown_failures() {
    let fixture = Fixture::new();
    let folder = fixture.repo.join("new-kit");
    fs::create_dir(&folder).unwrap();
    let file = RuleFile::parse(r#"version = 1
[[rule]]
id = "known"
engine = "eslint"
check = "no-var"
fix = "Use let."
"#, &folder).unwrap();
    let result = run_rules_at_base(&file, &fixture.repo, &[], &fixture.base, &["unknown".into(), "known".into()], disk_ports::disk_ports(), &mut std::io::sink());
    let [known, unknown] = result.runs.as_slice() else { panic!("{:?}", result.runs) };
    assert_eq!(known.rule, "known");
    assert_eq!(known.outcome, RuleOutcome::Findings(vec![]));
    assert_eq!(known.raw_chars, None);
    assert_eq!(known.files, Some(vec![]));
    assert_eq!(result.engines.len(), 1);
    assert_eq!(result.engines[0].version, None);
    assert_eq!(unknown.rule, "unknown");
    assert!(matches!(&unknown.outcome, RuleOutcome::Failed { code: None, stderr, .. } if stderr.contains("unknown")));
}
