//! `write_head_into`: the head lines of the `make accept` report that only the checks can see: the built `cctao`'s
//! version word, then each engine as that `cctao` sees it, from `cctao rules --json` over one rule per engine: the
//! engine's version and the tested line it falls in, or `untested` (`cli::accept_head_line`), when
//! `cctao` says it is available, else "not available" with `cctao`'s reason. Written to `00-head.md` in the folder it
//! is given, every time it is called; beside it `00-lines.txt`, one `engine|lines|version|line` row per listed engine
//! (`cli::accept_row`), which `scripts/accept.sh` reads for its tested lines. When the listing fails there is no
//! `00-lines.txt` (`write_lines_txt` removes one an earlier call wrote), and accept.sh says the tested lines were not
//! recorded.
//! Allowed past 150 lines: it holds one rule file const with one rule per engine.

use std::ffi::OsString;
use std::fs;
use std::path::Path;
use std::time::Duration;

use cli::{accept_head_line, accept_row};
use procio::{run, Cmd, ProcError};
use rules::Engine;
use serde_json::Value;

use crate::clean_cmd::clean_cmd;
use crate::cctao_env::cctao_env;
use crate::probe_failure::ProbeFailure;
use crate::read_version::read_version;
use crate::repo::Repo;
use crate::run_clean::run_clean;
use crate::temp_home::TempHome;
use crate::versions::VERSIONS;
use crate::write_lines_txt::write_lines_txt;

/// One rule per engine, only so `cctao rules` says whether each engine is available; nothing is checked with them.
/// head-git gives all three of its params in range, and head-cargo-metadata and head-swift-package their required
/// `layers`, since a rule without its required params is refused before anything runs.
const RULES: &str = r#"version = 1

[[rule]]
id = "head-clippy"
engine = "clippy"
check = "clippy::bool_comparison"
fix = "none"

[[rule]]
id = "head-swiftlint"
engine = "swiftlint"
check = "force_cast"
fix = "none"

[[rule]]
id = "head-ruff"
engine = "ruff"
check = "E711"
fix = "none"

[[rule]]
id = "head-ast-grep"
engine = "ast-grep"
check = "rules/head.yml"
fix = "none"

[[rule]]
id = "head-golangci-lint"
engine = "golangci-lint"
check = "staticcheck"
fix = "none"

[[rule]]
id = "head-pylint"
engine = "pylint"
check = "C0121"
fix = "none"

[[rule]]
id = "head-clang-tidy"
engine = "clang-tidy"
check = "readability-braces-around-statements"
fix = "none"

[[rule]]
id = "head-vulture"
engine = "vulture"
check = "V103"
fix = "none"

[[rule]]
id = "head-periphery"
engine = "periphery"
check = "unused"
fix = "none"

[[rule]]
id = "head-gitleaks"
engine = "gitleaks"
check = "aws-access-token"
fix = "none"

[[rule]]
id = "head-cargo-audit"
engine = "cargo-audit"
check = "all"
fix = "none"

[[rule]]
id = "head-eslint"
engine = "eslint"
check = "no-var"
fix = "none"

[[rule]]
id = "head-mypy"
engine = "mypy"
check = "arg-type"
fix = "none"

[[rule]]
id = "head-pmd"
engine = "pmd"
check = "category/java/bestpractices.xml/UnusedPrivateField"
fix = "none"

[[rule]]
id = "head-detekt"
engine = "detekt"
check = "MagicNumber"
fix = "none"

[[rule]]
id = "head-rubocop"
engine = "rubocop"
check = "Lint/UselessAssignment"
fix = "none"

[[rule]]
id = "head-phpstan"
engine = "phpstan"
check = "5"
fix = "none"

[[rule]]
id = "head-dart"
engine = "dart"
check = "unused_local_variable"
fix = "none"

[[rule]]
id = "head-markdownlint"
engine = "markdownlint"
check = "MD013"
fix = "none"

[[rule]]
id = "head-yamllint"
engine = "yamllint"
check = "truthy"
fix = "none"

[[rule]]
id = "head-actionlint"
engine = "actionlint"
check = "expression"
fix = "none"

[[rule]]
id = "head-hadolint"
engine = "hadolint"
check = "DL3006"
fix = "none"

[[rule]]
id = "head-vale"
engine = "vale"
check = "Vale.Spelling"
fix = "none"

[[rule]]
id = "head-stylelint"
engine = "stylelint"
check = "color-no-invalid-hex"
fix = "none"

[[rule]]
id = "head-sqlfluff"
engine = "sqlfluff"
check = "LT01"
fix = "none"

[[rule]]
id = "head-shellcheck"
engine = "shellcheck"
check = "SC2086"
fix = "none"

[[rule]]
id = "head-git"
engine = "git"
check = "test_ratio"
fix = "none"

[rule.params]
max_ratio = 2
floor = 50
test_paths = ["tests/**"]

[[rule]]
id = "head-cargo-metadata"
engine = "cargo-metadata"
check = "layers"
fix = "none"
params = { layers = ["libs"] }

[[rule]]
id = "head-swift-package"
engine = "swift-package"
check = "layers"
fix = "none"
params = { layers = ["libs"] }

[[rule]]
id = "head-tessera"
engine = "tessera"
check = "erosion"
fix = "none"
"#;

/// Writes the head part into `parts`, every time it is called, then hands `write_lines_txt` the tested-lines rows in
/// the listing's order, or `None` when the listing fails, which removes a `00-lines.txt` an earlier call left.
pub fn write_head_into(parts: &Path) {
    let cctao = version(env!("CARGO_BIN_EXE_cctao"), &["--version"]).unwrap_or_else(|text| text);
    let mut head = vec![format!("- cctao: {cctao}")];
    let rows = match engine_lines() {
        Ok(engines) => {
            let (lines, rows): (Vec<String>, Vec<String>) = engines.into_iter().unzip();
            head.extend(lines);
            Some(rows)
        }
        Err(why) => {
            head.push(why);
            None
        }
    };
    fs::write(parts.join("00-head.md"), head.join("\n") + "\n").expect("write the report head");
    write_lines_txt(parts, rows.as_deref());
}

/// One head line and one tested-lines row per rule of `cctao rules --json` over RULES, run in a throwaway repository
/// in the environment `cctao` gets; `Err` with the head line saying why when its answer holds no rules list.
fn engine_lines() -> Result<Vec<(String, String)>, String> {
    let repo = Repo::new();
    repo.write("tao.toml", RULES);
    let home = TempHome::new();
    let out = run_clean(env!("CARGO_BIN_EXE_cctao"), &["rules", "--json"], repo.path(), cctao_env(None, home.path()));
    let listing: Value = serde_json::from_slice(&out.stdout)
        .map_err(|e| format!("- engines: not recorded; cctao rules --json printed no JSON ({e})"))?;
    let Some(rules) = listing["rules"].as_array() else {
        return Err(format!("- engines: not recorded; cctao rules --json listed no rules: {listing}"));
    };
    Ok(rules.iter().map(engine_line).collect())
}

/// The head line and the row for one listed rule. Available: `accept_head_line` and `accept_row` from one version
/// probe. Not available: `- <engine>: not available (cctao: <why>)` and the `none` row. Panics on an engine name
/// `Engine::from_name` or VERSIONS does not know.
fn engine_line(rule: &Value) -> (String, String) {
    let name = rule["engine"].as_str().unwrap_or("?");
    let engine = Engine::from_name(name).unwrap_or_else(|| panic!("cctao listed engine {name}, which Engine does not name"));
    if rule["available"] != true {
        let why = rule["why"].as_str().unwrap_or("no reason given");
        return (format!("- {name}: not available (cctao: {why})"), accept_row(engine, None));
    }
    let (_, program, args) = VERSIONS
        .iter()
        .find(|(listed, ..)| *listed == name)
        .unwrap_or_else(|| panic!("cctao listed engine {name}, which VERSIONS does not name"));
    let probed = version(program, args);
    let version = probed.as_deref().map_err(String::as_str);
    (accept_head_line(engine, version), accept_row(engine, Some(version)))
}

/// What `program args` prints (stdout, else stderr), run in the temp folder and the environment `cctao` gets, read by
/// `read_version`: `Ok` with the version word the acceptance cases' `probed_version` reads. `Err` with the
/// `ProbeFailure` text to show otherwise: `NoVersion` when it finds none; `NotInstalled` when procio finds no such
/// program; `NoAnswer` when procio gives no answer otherwise; `Failed` when the program fails. markdownlint-cli2's
/// probe, `--help`, exits 2 after its version line, so exit 2 is its answer.
fn version(program: &str, args: &[&str]) -> Result<String, String> {
    let home = TempHome::new();
    let cmd = Cmd {
        timeout: Some(Duration::from_secs(120)),
        ..clean_cmd(OsString::from(program), args, &std::env::temp_dir(), cctao_env(None, home.path()))
    };
    let name = Path::new(program).file_name().and_then(|name| name.to_str()).unwrap_or(program);
    match run(&cmd) {
        Err(ProcError::NotFound { .. }) => Err(ProbeFailure::NotInstalled.to_string()),
        Err(e) => Err(ProbeFailure::NoAnswer(e.to_string()).to_string()),
        Ok(out) if out.code == Some(0) || (name == "markdownlint-cli2" && out.code == Some(2)) => {
            let printed = if out.stdout.is_empty() { &out.stderr } else { &out.stdout };
            read_version(program, &String::from_utf8_lossy(printed)).ok_or_else(|| ProbeFailure::NoVersion.to_string())
        }
        Ok(out) => {
            Err(ProbeFailure::Failed { program: program.to_string(), args: args.join(" "), code: out.code }.to_string())
        }
    }
}
