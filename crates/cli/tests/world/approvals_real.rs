//! ZIT: approval checks and loosening provenance through cli on disposable git histories.

use serde_json::{json, Value};
use std::ffi::OsString;
use std::fs;
use std::path::{Component, Path, PathBuf, Prefix};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

/// The variables passed on Windows when the parent has them (the list `clean_env` passes): SystemRoot, the
/// temporary folders TEMP and TMP, then the machine-wide variables of a session.
const WINDOWS_SESSION: &[&str] = &[
    "SystemRoot", "TEMP", "TMP", "windir", "SystemDrive", "ProgramData", "ProgramFiles", "ProgramFiles(x86)",
    "ProgramW6432", "CommonProgramFiles", "CommonProgramFiles(x86)", "ALLUSERSPROFILE", "PUBLIC", "PATHEXT", "OS",
    "PROCESSOR_ARCHITECTURE", "NUMBER_OF_PROCESSORS",
];

/// `path` with a verbatim disk prefix in its plain form (`\\?\C:\x` is `C:\x`), which Windows OpenSSH and Git's
/// ssh-keygen take; any other path as given.
fn plain(path: &Path) -> PathBuf {
    let mut parts = path.components();
    match parts.next() {
        Some(Component::Prefix(prefix)) => match prefix.kind() {
            Prefix::VerbatimDisk(letter) => Path::new(&format!("{}:", char::from(letter))).join(parts.as_path()),
            _ => path.into(),
        },
        _ => path.into(),
    }
}

struct TempFolder(PathBuf);

impl TempFolder {
    fn new() -> Self {
        loop {
            let n = NEXT.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!("cctao-approvals-{}-{n}", std::process::id()));
            match fs::create_dir(&path) {
                Ok(()) => return Self(plain(&fs::canonicalize(path).unwrap())),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => panic!("cannot make {}: {e}", path.display()),
            }
        }
    }
}

impl Drop for TempFolder {
    fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
}

struct Repo {
    temp: TempFolder,
    repo: PathBuf,
    home: PathBuf,
}

impl Repo {
    fn new() -> Self {
        let temp = TempFolder::new();
        let repo = temp.0.join("repo");
        let home = temp.0.join("home");
        fs::create_dir(&repo).unwrap();
        fs::create_dir(&home).unwrap();
        if cfg!(windows) {
            fs::create_dir_all(home.join("AppData").join("Roaming")).unwrap();
            fs::create_dir_all(home.join("AppData").join("Local")).unwrap();
        }
        let result = Self { temp, repo, home };
        result.git(&["init", "-q"]);
        result
    }

    fn command(&self, program: &str, args: &[&str]) -> String {
        let mut cmd = procio::Cmd::new(program);
        cmd.cwd = Some(self.repo.clone());
        cmd.env_remove = std::env::vars_os().map(|(name, _)| name).collect();
        cmd.env = vec![
            ("PATH".into(), std::env::var_os("PATH").unwrap_or_else(|| "/usr/bin:/bin".into())),
            ("HOME".into(), self.home.as_os_str().into()),
            ("TMPDIR".into(), self.temp.0.as_os_str().into()),
            ("GIT_CONFIG_NOSYSTEM".into(), "1".into()),
        ];
        // Windows programs build their folders from these; the test home keeps the run off the real profile (the
        // pattern of tests/validation/clean_env.rs and cctao_env.rs).
        if cfg!(windows) {
            let session = WINDOWS_SESSION.iter().filter_map(|var| std::env::var_os(var).map(|value| (var.into(), value)));
            cmd.env.extend(session);
            cmd.env.push(("USERPROFILE".into(), self.home.as_os_str().into()));
            cmd.env.push(("APPDATA".into(), self.home.join("AppData").join("Roaming").into()));
            cmd.env.push(("LOCALAPPDATA".into(), self.home.join("AppData").join("Local").into()));
        }
        cmd.args = args.iter().map(OsString::from).collect();
        let output = procio::run(&cmd).unwrap_or_else(|e| panic!("{program} {args:?}: {e}"));
        assert_eq!(output.code, Some(0), "{program} {args:?}: {}", String::from_utf8_lossy(&output.stderr));
        String::from_utf8(output.stdout).unwrap().trim().to_owned()
    }

    fn git(&self, args: &[&str]) -> String {
        let mut all = vec!["-c", "core.hooksPath=/dev/null", "-c", "user.name=Test", "-c", "user.email=test@example.invalid", "-c", "commit.gpgsign=false"];
        all.extend_from_slice(args);
        self.command("git", &all)
    }

    fn write(&self, path: &str, text: &str) {
        let path = self.repo.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn commit(&self, name: &str, email: &str, signed: bool) -> String {
        self.git(&["add", "-A"]);
        let author = format!("{name} <{email}>");
        let mut args = vec!["commit", "-q", "--allow-empty", "--author", &author, "-m", "change"];
        if signed { args.push("-S"); }
        self.git(&args);
        self.git(&["rev-parse", "HEAD"])
    }

    fn run(&self, args: &[&str]) -> (u8, String, String) {
        let args = args.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = cli::run(&args, &self.repo, &mut out, &mut err);
        (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
    }

    fn json(&self, args: &[&str]) -> Value {
        let (code, out, err) = self.run(args);
        assert!(code <= 1, "exit {code}, stdout: {out}, stderr: {err}");
        serde_json::from_str(&out).unwrap_or_else(|e| panic!("{e}: stdout: {out}, stderr: {err}"))
    }

    fn path(&self) -> String {
        PathBuf::from(self.git(&["rev-parse", "--show-toplevel"]))
            .components()
            .collect::<PathBuf>()
            .join("tao.toml")
            .display()
            .to_string()
    }
}

const RULE: &str = r#"version = 1
[[rule]]
id = "test-ratio"
engine = "git"
check = "test_ratio"
paths = ["src/**", "tests/**"]
fix = "Balance the change."
only_with_base = true
[rule.params]
max_ratio = 1.5
floor = 1
test_paths = ["tests/**"]
"#;
const EXCEPTION: &str = r#"
[[exception]]
rule = "test-ratio"
path = "tests/a_tests.rs"
reason = "legacy"
approved = "Ana <ana@example.com>"
expires = "2099-12-31"
"#;

fn rules(by: Option<&str>, exception: bool) -> String {
    let mut text = RULE.to_string();
    if let Some(by) = by { text.push_str(&format!("\n[approvals]\nby = \"{by}\"\n")); }
    if exception { text.push_str(EXCEPTION); }
    text
}

fn base(repo: &Repo, by: Option<&str>) -> String {
    repo.write("tao.toml", &rules(by, false));
    repo.write("src/lib.rs", "base code\n");
    repo.write("tests/a_tests.rs", "base test\n");
    repo.commit("Base", "base@example.com", false)
}

fn add_exception(repo: &Repo, by: Option<&str>) {
    repo.write("tao.toml", &rules(by, true));
    repo.write("src/lib.rs", "base code\nadded code\n");
    repo.write("tests/a_tests.rs", "base test\none\ntwo\nthree\nfour\nfive\nsix\n");
}

fn check(repo: &Repo, base: &str, by: &str, why: Option<&str>) {
    let report = repo.json(&["check", "--base", base, "--json"]);
    assert_eq!(report["approvals"], json!({"by": by, "checked": true}));
    match why {
        Some(why) => {
            assert_eq!(report["unverified"], json!([{
                "rule": "test-ratio", "path": "tests/a_tests.rs", "what": null,
                "expires": "2099-12-31", "reason": "legacy", "approved": "Ana <ana@example.com>", "why": why
            }]));
            assert!(report["findings"].as_array().unwrap().iter().any(|f| f["rule"] == "test-ratio"));
            assert!(report["silenced"].as_array().unwrap().is_empty());
        }
        None => assert_eq!(report["unverified"], json!([])),
    }
}

fn loosened(repo: &Repo, base: &str) -> Vec<Value> {
    let result = repo.json(&["rules", "--loosened", "--base", base, "--json"]);
    let entries = result["loosened"].as_array().unwrap();
    assert_eq!(result["count"], entries.len());
    entries.clone()
}

fn entry<'a>(entries: &'a [Value], kind: &str) -> &'a Value {
    let found: Vec<_> = entries.iter().filter(|v| v["kind"] == kind).collect();
    assert_eq!(found.len(), 1, "{kind}: {entries:?}");
    found[0]
}

fn author_case(email: &str, why: Option<&str>) {
    let repo = Repo::new();
    let base = base(&repo, Some("author"));
    add_exception(&repo, Some("author"));
    let commit = repo.commit("Ana", email, false);
    let entries = loosened(&repo, &base);
    let exception = entry(&entries, "exception_added");
    assert_eq!(exception["who"], json!({"commit": commit, "author": format!("Ana <{email}>")}));
    assert_eq!(exception["approval"], why.map_or_else(|| "verified".to_owned(), |w| format!("not verified: {w}")));
    check(&repo, &base, "author", why);
}

macro_rules! row {
    ($name:ident, $fun:ident, $($arg:expr),+ $(,)?) => {
        #[test]
        fn $name() { $fun($($arg),+); }
    };
}
row!(author_approver_ignores_case, author_case, "ANA@example.com", None);
row!(author_other_is_unverified, author_case, "other@example.com", Some("author other@example.com is not the approver ana@example.com"));

fn invalid_base_case(base_text: &str) {
    let repo = Repo::new();
    repo.write("tao.toml", base_text);
    let base = repo.commit("Base", "base@example.com", false);
    repo.write("tao.toml", &rules(Some("author"), false));
    let (code, out, err) = repo.run(&["check", "--base", &base]);
    assert_eq!(code, 2, "stdout: {out}\nstderr: {err}");
    assert!(out.contains(&format!("{} (at {base})", repo.path())), "{out}");
}
row!(check_rejects_invalid_base_toml, invalid_base_case, "version = [\n");
row!(check_rejects_invalid_base_rule_file, invalid_base_case, "version = 2\n");

#[test]
fn working_tree_exception_is_not_committed() {
    let repo = Repo::new();
    let base = base(&repo, Some("author"));
    add_exception(&repo, Some("author"));
    let entries = loosened(&repo, &base);
    let exception = entry(&entries, "exception_added");
    assert_eq!(exception["who"], Value::Null);
    assert_eq!(exception["why"], "not committed");
    assert_eq!(exception["approval"], "not verified: not committed");
    let (_, text, _) = repo.run(&["rules", "--loosened", "--base", &base]);
    assert!(text.lines().any(|line| line.contains("exception_added") && line.ends_with("  (not committed)")), "{text}");
    check(&repo, &base, "author", Some("not committed"));
    let report = repo.json(&["check", "--json"]);
    assert_eq!(report["approvals"], json!({"by": "author", "checked": false}));
    assert_eq!(report["unverified"], json!([]));
}

#[test]
fn side_branch_exception_names_its_own_commit() {
    let repo = Repo::new();
    let base = base(&repo, Some("author"));
    repo.git(&["checkout", "-q", "-b", "side"]);
    add_exception(&repo, Some("author"));
    let side = repo.commit("Ana", "ana@example.com", false);
    repo.git(&["checkout", "-q", "--detach", &base]);
    repo.git(&["merge", "-q", "--no-ff", "side", "-m", "merge side"]);
    let entries = loosened(&repo, &base);
    let exception = entry(&entries, "exception_added");
    assert_eq!(exception["who"], json!({"commit": side, "author": "Ana <ana@example.com>"}));
    assert_eq!(exception["approval"], "verified");
    check(&repo, &base, "author", None);
}

#[test]
fn removed_approvals_still_govern_the_change() {
    let repo = Repo::new();
    let base = base(&repo, Some("author"));
    add_exception(&repo, None);
    repo.commit("Other", "other@example.com", false);
    let entries = loosened(&repo, &base);
    entry(&entries, "approvals_weakened");
    assert_eq!(entry(&entries, "exception_added")["approval"], "not verified: author other@example.com is not the approver ana@example.com");
    check(&repo, &base, "author", Some("author other@example.com is not the approver ana@example.com"));
}

#[test]
fn separate_loosenings_name_their_own_commits() {
    let repo = Repo::new();
    let base = base(&repo, None);
    let warning = RULE.replace("fix = ", "severity = \"warning\"\nfix = ");
    repo.write("tao.toml", &warning);
    let first = repo.commit("Ana", "ana@example.com", false);
    repo.write("tao.toml", &warning.replace("fix = ", "exclude = [\"gen/**\"]\nfix = "));
    let second = repo.commit("Ben", "ben@example.com", false);
    let entries = loosened(&repo, &base);
    assert_eq!(entries.len(), 2);
    assert_eq!(entry(&entries, "severity_lowered")["who"], json!({"commit": first, "author": "Ana <ana@example.com>"}));
    assert_eq!(entry(&entries, "exclude_added")["who"], json!({"commit": second, "author": "Ben <ben@example.com>"}));
    assert!(entry(&entries, "severity_lowered").get("approval").is_none());
    let (_, text, _) = repo.run(&["rules", "--loosened", "--base", &base]);
    assert!(text.lines().any(|line| line.contains("severity_lowered") && line.ends_with(&format!("  by Ana <ana@example.com> ({})", &first[..12]))), "{text}");
    assert!(text.lines().any(|line| line.contains("exclude_added") && line.ends_with(&format!("  by Ben <ben@example.com> ({})", &second[..12]))), "{text}");
}

fn edited_ast_grep_file_case(path: &str) {
    let repo = Repo::new();
    repo.write("tao.toml", &format!("version = 1\n[[rule]]\nid = \"shape\"\nengine = \"ast-grep\"\ncheck = \"{path}\"\nfix = \"fix\"\n"));
    repo.write("rules/x.yml", "id: shape\nrule:\n  pattern: old\n");
    let base = repo.commit("Base", "base@example.com", false);
    repo.write("rules/x.yml", "id: shape\nrule:\n  pattern: new\n");
    let changed = repo.commit("Ana", "ana@example.com", false);
    let entries = loosened(&repo, &base);
    assert_eq!(entries.len(), 1);
    let item = entry(&entries, "check_file_changed");
    assert_eq!(item["about"], "shape");
    assert_eq!(item["after"], path);
    assert_eq!(item["who"], json!({"commit": changed, "author": "Ana <ana@example.com>"}));
}
row!(edited_ast_grep_file_names_its_commit, edited_ast_grep_file_case, "rules/x.yml");
row!(edited_dot_prefixed_ast_grep_file_names_its_commit, edited_ast_grep_file_case, "./rules/x.yml");

fn signature_case(signed: bool, why: Option<&str>) {
    let repo = Repo::new();
    // `/` separators: a form both Windows OpenSSH and Git's MSYS ssh-keygen take.
    let key = repo.temp.0.join("signing_key").to_str().unwrap().replace('\\', "/");
    let key = key.as_str();
    repo.command("ssh-keygen", &["-q", "-t", "ed25519", "-N", "", "-f", key]);
    let pubkey = fs::read_to_string(format!("{key}.pub")).unwrap();
    let allowed = repo.temp.0.join("allowed_signers");
    fs::write(&allowed, format!("ana@example.com {}\n", pubkey.trim())).unwrap();
    repo.git(&["config", "--local", "gpg.format", "ssh"]);
    repo.git(&["config", "--local", "user.signingkey", key]);
    repo.git(&["config", "--local", "gpg.ssh.allowedSignersFile", &allowed.to_str().unwrap().replace('\\', "/")]);
    let base = base(&repo, Some("signature"));
    add_exception(&repo, Some("signature"));
    repo.commit("Ana", "ana@example.com", signed);
    let entries = loosened(&repo, &base);
    assert_eq!(entry(&entries, "exception_added")["approval"], why.map_or_else(|| "verified".to_owned(), |w| format!("not verified: {w}")));
    check(&repo, &base, "signature", why);
}
row!(signed_by_approver_is_verified, signature_case, true, None);
row!(unsigned_is_not_verified, signature_case, false, Some("no good signature"));
