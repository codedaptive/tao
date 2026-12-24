use super::folder::FOLDER;
use super::row::Row;
use crate::types::{Hit, Stop};
use rules::{RelPath, NO_FILE_UNDER_PATHS_WHY};
use std::path::Path;

const OFFENSES: Answer = (1, include_bytes!("fixtures/check_offenses.json"), b"");
const REPO: Answer = (0, include_bytes!("fixtures/show_cops_repo.txt"), b"");
const STOCK: Answer = (0, include_bytes!("fixtures/show_cops_stock.txt"), b"");
const LIST: Answer = (0, include_bytes!("fixtures/list_stock.txt"), b"");
/// The check run's fixed arguments: rubocop runs without --no-server on Windows.
const FIXED: &[&str] = if cfg!(windows) {
    &["--cache", "false", "--format", "json", "--ignore-disable-comments"]
} else {
    &["--cache", "false", "--no-server", "--format", "json", "--ignore-disable-comments"]
};

/// An exit code, stdout and stderr.
type Answer = (i32, &'static [u8], &'static [u8]);

fn check_args(check: &str, config: Option<&str>) -> Vec<String> {
    narrowed_args(check, config, &["."])
}

/// The check run's arguments ending in `tail`: `.`, or `--force-exclusion` and the paths given.
fn narrowed_args(check: &str, config: Option<&str>, tail: &[&str]) -> Vec<String> {
    let mut args: Vec<String> = FIXED.iter().map(|arg| arg.to_string()).collect();
    args.push(format!("--only={check}"));
    args.extend(config.map(|config| format!("--config={config}")));
    args.extend(tail.iter().map(|arg| arg.to_string()));
    args
}

fn args(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| item.to_string()).collect()
}

fn hit(path: &str, line: u32, col: u32, what: &str) -> Hit {
    Hit { path: RelPath::new(path), line: Some(line), col: Some(col), what: what.to_string() }
}

fn failed(stderr: &str) -> Result<Vec<Hit>, Stop> {
    Err(Stop::Failed { code: None, stderr: stderr.to_string() })
}

pub(super) fn rows() -> Vec<Row> {
    let list = args(&["--list-target-files", "--force-default-config", "."]);
    let useless = "Lint/UselessAssignment";
    let in_scope = "paths = [\"example.rb\", \"lib/other.rb\"]\n";
    let options = Path::new(FOLDER).join(".rubocop");
    vec![
        Row { name: ".rubocop file", rule: "", dot_rubocop: Some("--except Lint\n"), only: &[], answers: [OFFENSES, STOCK, STOCK, LIST],
            want: failed(&format!("{} gives rubocop options of its own; cctao runs rubocop with its own options only", options.display())),
            commands: vec![], chars: None },
        Row { name: "hits, with a config, probes after the check", rule: "config = \"ci/rubocop.yml\"\npaths = [\"example.rb\", \"lib/other.rb\"]\n",
            dot_rubocop: None, only: &[], answers: [OFFENSES, STOCK, STOCK, LIST],
            want: Ok(vec![
                hit("example.rb", 4, 3, "Useless assignment to variable - `unused`."),
                hit("example.rb", 5, 3, "Useless assignment to variable - `quiet`."),
                hit("lib/other.rb", 4, 3, "Useless assignment to variable - `left`."),
            ]),
            commands: vec![check_args(useless, Some("ci/rubocop.yml")), args(&["--show-cops=Lint/UselessAssignment", "--debug", "--config=ci/rubocop.yml"]), list.clone()],
            chars: Some(1971) },
        Row { name: "todo file names the cop", rule: "", dot_rubocop: None, only: &[], answers: [OFFENSES, REPO, STOCK, LIST],
            want: failed("rubocop's todo file /private/tmp/rubocop-fx.VqLSFl/repo/.rubocop_todo.yml names Lint/UselessAssignment on line 4: a todo file is a list of exceptions, and exceptions go in the rule file"),
            commands: vec![check_args(useless, None), args(&["--show-cops=Lint/UselessAssignment", "--debug"])], chars: Some(1971) },
        Row { name: "exclude beyond the stock one", rule: "", dot_rubocop: None, only: &[], answers: [OFFENSES, REPO, STOCK, LIST],
            want: failed("the repository's rubocop config excludes \"/private/tmp/rubocop-fx.VqLSFl/repo/legacy/**/*\" from Style/StringLiterals, beyond rubocop's stock Exclude; exceptions go in the rule file"),
            commands: vec![check_args("Style/StringLiterals", None), args(&["--show-cops=Style/StringLiterals", "--debug"]), args(&["--show-cops=Style/StringLiterals", "--force-default-config"])],
            chars: Some(1971) },
        Row { name: "the stock exclude", rule: in_scope, dot_rubocop: None, only: &[], answers: [OFFENSES, REPO, STOCK, LIST], want: Ok(vec![]),
            commands: vec![check_args("Style/Documentation", None), args(&["--show-cops=Style/Documentation", "--debug"]), args(&["--show-cops=Style/Documentation", "--force-default-config"]), list.clone()],
            chars: Some(1971) },
        Row { name: "a file left out", rule: "", dot_rubocop: None, only: &[], answers: [OFFENSES, STOCK, STOCK, LIST],
            want: failed("the repository's rubocop config (AllCops Exclude or Include) leaves out Rakefile, a file in the rule's paths; exceptions go in the rule file"),
            commands: vec![check_args(useless, None), args(&["--show-cops=Lint/UselessAssignment", "--debug"]), list.clone()], chars: Some(1971) },
        Row { name: "no file inspected in scope", rule: "paths = [\"docs/**\"]\n", dot_rubocop: None, only: &[], answers: [OFFENSES, STOCK, STOCK, LIST],
            want: Err(Stop::NoFiles { why: "no file rubocop inspects is in the rule's paths".to_string() }),
            commands: vec![check_args(useless, None), args(&["--show-cops=Lint/UselessAssignment", "--debug"]), list.clone()], chars: Some(1971) },
        Row { name: "paths given: the check run on them, files elsewhere not judged left out", rule: "", dot_rubocop: None, only: &["example.rb"],
            answers: [OFFENSES, STOCK, STOCK, LIST],
            want: Ok(vec![
                hit("example.rb", 4, 3, "Useless assignment to variable - `unused`."),
                hit("example.rb", 5, 3, "Useless assignment to variable - `quiet`."),
                hit("lib/other.rb", 4, 3, "Useless assignment to variable - `left`."),
            ]),
            commands: vec![narrowed_args(useless, None, &["--force-exclusion", "./example.rb"]), args(&["--show-cops=Lint/UselessAssignment", "--debug"]), list.clone()],
            chars: Some(1971) },
        Row { name: "paths given: a file under them left out", rule: "", dot_rubocop: None, only: &["example.rb", "legacy/d.rb"],
            answers: [OFFENSES, STOCK, STOCK, LIST],
            want: failed("the repository's rubocop config (AllCops Exclude or Include) leaves out legacy/d.rb, a file in the rule's paths; exceptions go in the rule file"),
            commands: vec![narrowed_args(useless, None, &["--force-exclusion", "./example.rb", "./legacy/d.rb"]), args(&["--show-cops=Lint/UselessAssignment", "--debug"]), list.clone()],
            chars: Some(1971) },
        Row { name: "paths given: no file inspected in scope", rule: "paths = [\"docs/**\"]\n", dot_rubocop: None, only: &["docs/x.rb"],
            answers: [OFFENSES, STOCK, STOCK, LIST],
            want: Err(Stop::NoFiles { why: NO_FILE_UNDER_PATHS_WHY.to_string() }),
            commands: vec![narrowed_args(useless, None, &["--force-exclusion", "./docs/x.rb"]), args(&["--show-cops=Lint/UselessAssignment", "--debug"]), list.clone()],
            chars: Some(1971) },
        Row { name: "a probe fails", rule: "", dot_rubocop: None, only: &[],
            answers: [OFFENSES, (2, b"", b"Failed to open TCP connection to 127.0.0.1:9 (Connection refused)\n"), STOCK, LIST],
            want: Err(Stop::Failed { code: Some(2), stderr: "Failed to open TCP connection to 127.0.0.1:9 (Connection refused)\n".to_string() }),
            commands: vec![check_args(useless, None), args(&["--show-cops=Lint/UselessAssignment", "--debug"])], chars: Some(1971) },
        Row { name: "stock cop settings fail", rule: in_scope, dot_rubocop: None, only: &[],
            answers: [OFFENSES, REPO, (2, b"", b"stock unavailable"), LIST],
            want: Err(Stop::Failed { code: Some(2), stderr: "stock unavailable".into() }),
            commands: vec![check_args("Style/Documentation", None), args(&["--show-cops=Style/Documentation", "--debug"]), args(&["--show-cops=Style/Documentation", "--force-default-config"])],
            chars: Some(1971) },
        Row { name: "stock file list fails", rule: in_scope, dot_rubocop: None, only: &[],
            answers: [OFFENSES, STOCK, STOCK, (2, b"", b"list unavailable")],
            want: Err(Stop::Failed { code: Some(2), stderr: "list unavailable".into() }),
            commands: vec![check_args(useless, None), args(&["--show-cops=Lint/UselessAssignment", "--debug"]), list],
            chars: Some(1971) },
        Row { name: "an unknown cop stops the check run", rule: "", dot_rubocop: None, only: &[],
            answers: [(2, include_bytes!("fixtures/check_unknown.json"), include_bytes!("fixtures/check_unknown_stderr.txt")), STOCK, STOCK, LIST],
            want: Err(Stop::UnknownCheck { said: "Unrecognized cop or department: Style/NoSuchCop.".to_string() }),
            commands: vec![check_args("Style/NoSuchCop", None)], chars: Some(9875) },
    ]
}
