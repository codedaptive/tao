// codechi:test zut
use super::{Entry, KeptFacts, KeysFacts, LastLine, LogFacts, Seen, StateFacts};
use super::state_text::state_text;
use crate::home_files::StateBound;
use std::path::PathBuf;

fn entry<T>(path: &str, seen: Seen<T>) -> Entry<T> {
    Entry { path: PathBuf::from(path), seen }
}

fn last(time: &str, folder: &str) -> Option<LastLine> {
    Some(LastLine { time: time.to_string(), folder: folder.to_string() })
}

pub(super) fn everything() -> StateFacts {
    let telemetry = vec![
        entry(
            "/h/.local/state/cctao/telemetry/aaaa.jsonl",
            Seen::Read(LogFacts {
                bytes: 1_572_864,
                lines: 40,
                older: Seen::Missing,
                last: last("2026-11-25T10:00:00Z", "/work/tao"),
            }),
        ),
        entry("/h/.local/state/cctao/telemetry/bbbb.jsonl", Seen::NotRead("is a symbolic link".to_string())),
        entry(
            "/h/.local/state/cctao/telemetry/cccc.jsonl",
            Seen::Read(LogFacts { bytes: 0, lines: 0, older: Seen::Read(2048), last: None }),
        ),
    ];
    home(KeptFacts {
        folder: entry("/h/.local/state/cctao", Seen::Read(())),
        recording: true,
        config: entry("/h/.config/cctao/config.toml", Seen::Missing),
        overrides: Ok(vec![]),
        savings: entry(
            "/h/.local/state/cctao/savings.jsonl",
            Seen::Read(LogFacts {
                bytes: 319_488,
                lines: 1200,
                older: Seen::Read(16_777_216),
                last: last("2026-11-26T08:00:00Z", "/work/tao"),
            }),
        ),
        telemetry: entry("/h/.local/state/cctao/telemetry", Seen::Read(telemetry)),
        sessions: entry(
            "/h/.local/state/cctao/sessions",
            Seen::Read(KeysFacts { files: 3, bytes: 900, oldest: Some(1_793_000_000) }),
        ),
        installed: entry("/h/.local/state/cctao/installed", Seen::Read(120)),
        imports: entry(
            "/h/.local/state/cctao/imports.jsonl",
            Seen::Read(LogFacts {
                bytes: 600,
                lines: 2,
                older: Seen::Missing,
                last: last("2026-11-27T09:00:00Z", "/work/tao"),
            }),
        ),
    })
}

pub(super) fn under_folder(folder: Seen<()>) -> StateFacts {
    home(KeptFacts {
        recording: false,
        config: entry("/h/.config/cctao/config.toml", Seen::NotRead("unknown key `x`".to_string())),
        overrides: Ok(vec![]),
        savings: entry("/h/.local/state/cctao/savings.jsonl", below(&folder)),
        telemetry: entry("/h/.local/state/cctao/telemetry", below(&folder)),
        sessions: entry("/h/.local/state/cctao/sessions", below(&folder)),
        installed: entry("/h/.local/state/cctao/installed", below(&folder)),
        imports: entry("/h/.local/state/cctao/imports.jsonl", below(&folder)),
        folder: entry("/h/.local/state/cctao", folder.clone()),
    })
}

fn below<T>(folder: &Seen<()>) -> Seen<T> {
    match folder {
        Seen::NotRead(why) => Seen::NotRead(why.clone()),
        _ => Seen::Missing,
    }
}

fn home(kept: KeptFacts) -> StateFacts {
    StateFacts { home_var: "HOME", bound: StateBound::DEFAULT, kept: Some(kept) }
}

pub(super) fn no_home() -> StateFacts {
    StateFacts { home_var: "USERPROFILE", bound: StateBound::DEFAULT, kept: None }
}

pub(super) fn sparse() -> StateFacts {
    let mut facts = everything();
    let kept = facts.kept.as_mut().unwrap();
    kept.config.seen = Seen::Read(());
    kept.sessions.seen = Seen::Read(KeysFacts { files: 0, bytes: 0, oldest: None });
    kept.savings.seen = Seen::Read(LogFacts {
        bytes: 0, lines: 0, older: Seen::NotRead("denied".into()), last: None,
    });
    kept.telemetry.seen = Seen::Read(vec![entry("gone.jsonl", Seen::Missing)]);
    facts
}

const SAVINGS: &str = "  each line: time, folder, verb, output and baseline tokens, session\n";
const TELEMETRY: &str = "  each line: time, version, folder, head, base, base mode, kind, paths, exit, engines, and each \
                         rule's state with its findings' path, line and message\n";
const KEYS: &str = "  each line: a rule, its engine, and hashes of the files its run read\n";
const IMPORTS: &str = "  each line: time, folder, the rule file, the ruff settings file renamed or cut, the cut tables' bytes \
                       and offsets, each written file's hash; or the import a restore closed\n";
const BOUND: &str = "bound: each log 16 MiB, one older file kept; keys files unchanged for 30 days removed\n";

#[test]
fn state_text_given_sizes_and_lines() {
    let all_there = [
        "state folder: /h/.local/state/cctao\n",
        "recording: on (turn off: cctao state off)\n",
        "config: /h/.config/cctao/config.toml (missing: defaults)\n",
        "overrides: none\n",
        "savings log: /h/.local/state/cctao/savings.jsonl, 1200 lines, 312 KB, older 16.0 MiB, last 2026-11-26T08:00:00Z\n",
        SAVINGS,
        "telemetry: /h/.local/state/cctao/telemetry, 3 repositories, 1.6 MiB in all\n",
        "  aaaa  40 lines, 1.5 MiB, last 2026-11-25T10:00:00Z  /work/tao\n",
        "  bbbb  (not read: is a symbolic link)\n",
        "  cccc  0 lines, 0 B\n",
        TELEMETRY,
        "session keys: /h/.local/state/cctao/sessions, 3 files, 900 B in all, oldest 2026-10-26\n",
        KEYS,
        "install record: /h/.local/state/cctao/installed\n",
        "import record: /h/.local/state/cctao/imports.jsonl, 2 lines, 600 B, last 2026-11-27T09:00:00Z\n",
        IMPORTS,
        BOUND,
    ];
    let sparse_lines = [
        "state folder: /h/.local/state/cctao\n",
        "recording: on (turn off: cctao state off)\n",
        "config: /h/.config/cctao/config.toml\n",
        "overrides: none\n",
        "savings log: /h/.local/state/cctao/savings.jsonl, 0 lines, 0 B, older (not read: denied)\n",
        SAVINGS,
        "telemetry: /h/.local/state/cctao/telemetry, 1 repositories, 0 B in all\n",
        "  gone  (none)\n",
        TELEMETRY,
        "session keys: /h/.local/state/cctao/sessions, 0 files, 0 B in all\n",
        KEYS,
        "install record: /h/.local/state/cctao/installed\n",
        "import record: /h/.local/state/cctao/imports.jsonl, 2 lines, 600 B, last 2026-11-27T09:00:00Z\n",
        IMPORTS,
        BOUND,
    ];
    let none_there = [
        "state folder: /h/.local/state/cctao (none)\n",
        "recording: off (turn on: cctao state on)\n",
        "config: /h/.config/cctao/config.toml (ignored: unknown key `x`)\n",
        "overrides: none\n",
        "savings log: /h/.local/state/cctao/savings.jsonl (none)\n",
        SAVINGS,
        "telemetry: /h/.local/state/cctao/telemetry (none)\n",
        TELEMETRY,
        "session keys: /h/.local/state/cctao/sessions (none)\n",
        KEYS,
        "install record: /h/.local/state/cctao/installed (none)\n",
        "import record: /h/.local/state/cctao/imports.jsonl (none)\n",
        IMPORTS,
        BOUND,
    ];
    let why = "/h/.local is a symbolic link";
    let refused = [
        "state folder: /h/.local/state/cctao (not read: /h/.local is a symbolic link)\n",
        "recording: off (turn on: cctao state on)\n",
        "config: /h/.config/cctao/config.toml (ignored: unknown key `x`)\n",
        "overrides: none\n",
        "savings log: /h/.local/state/cctao/savings.jsonl (not read: /h/.local is a symbolic link)\n",
        SAVINGS,
        "telemetry: /h/.local/state/cctao/telemetry (not read: /h/.local is a symbolic link)\n",
        TELEMETRY,
        "session keys: /h/.local/state/cctao/sessions (not read: /h/.local is a symbolic link)\n",
        KEYS,
        "install record: /h/.local/state/cctao/installed (not read: /h/.local is a symbolic link)\n",
        "import record: /h/.local/state/cctao/imports.jsonl (not read: /h/.local is a symbolic link)\n",
        IMPORTS,
        BOUND,
    ];
    let no_home_line = ["state folder: none (no USERPROFILE set): cctao keeps nothing\n"];
    let mut full = everything();
    let Seen::Read(files) = &mut full.kept.as_mut().unwrap().telemetry.seen else { panic!("missing telemetry") };
    let Seen::Read(cccc) = &mut files[2].seen else { panic!("missing cccc log") };
    cccc.older = Seen::Read(60_000);
    let mut active = full.clone();
    active.kept.as_mut().unwrap().overrides = Ok(vec!["config_through_link".into(), "records_through_links".into()]);
    let mut not_applied = full.clone();
    not_applied.kept.as_mut().unwrap().overrides = Err("config is not trusted".into());
    for (name, facts, expected) in [
        ("two settings", active, all_there.concat().replace("overrides: none\n", "overrides: config_through_link, records_through_links\n")),
        ("not applied", not_applied, all_there.concat().replace("overrides: none\n", "overrides: not applied: config is not trusted\n")),
        ("sparse", sparse(), sparse_lines.concat()),
        ("everything there", full, all_there.concat()),
        ("nothing there", under_folder(Seen::Missing), none_there.concat()),
        ("state folder refused", under_folder(Seen::NotRead(why.to_string())), refused.concat()),
        ("no home folder", no_home(), no_home_line.concat()),
    ] {
        assert_eq!(state_text(&facts), expected, "{name}");
    }
}
