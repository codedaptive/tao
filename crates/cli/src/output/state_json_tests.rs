// codechi:test zut
use super::Seen;
use super::state_json::state_json;
use super::state_text_tests::{everything, no_home, under_folder};
use serde_json::{json, Value};

fn bound() -> Value {
    json!({"log_bytes": 16_777_216, "older_files": 1, "keys_bytes": 16_777_216, "keys_idle_secs": 2_592_000})
}

fn all_there() -> Value {
    json!({
        "state_folder": "/h/.local/state/cctao",
        "recording": true,
        "config": {"path": "/h/.config/cctao/config.toml", "missing": true, "ignored": null},
        "savings": {
            "path": "/h/.local/state/cctao/savings.jsonl", "bytes": 319_488, "lines": 1200,
            "last": {"time": "2026-11-26T08:00:00Z", "folder": "/work/tao"}, "older_bytes": 16_777_216,
        },
        "telemetry": {"path": "/h/.local/state/cctao/telemetry", "repositories": 3, "bytes": 1_574_912, "files": [
            {
                "path": "/h/.local/state/cctao/telemetry/aaaa.jsonl", "bytes": 1_572_864, "lines": 40,
                "last": {"time": "2026-11-25T10:00:00Z", "folder": "/work/tao"}, "older_bytes": null,
            },
            {
                "path": "/h/.local/state/cctao/telemetry/bbbb.jsonl", "bytes": null, "lines": null, "last": null,
                "older_bytes": null, "not_read": "is a symbolic link",
            },
            {
                "path": "/h/.local/state/cctao/telemetry/cccc.jsonl", "bytes": 0, "lines": 0, "last": null,
                "older_bytes": 2048,
            },
        ]},
        "sessions": {"path": "/h/.local/state/cctao/sessions", "files": 3, "bytes": 900, "oldest": "2026-10-26"},
        "installed": {"path": "/h/.local/state/cctao/installed", "bytes": 120, "lines": null, "last": null},
        "imports": {
            "path": "/h/.local/state/cctao/imports.jsonl", "bytes": 600, "lines": 2,
            "last": {"time": "2026-11-27T09:00:00Z", "folder": "/work/tao"}, "older_bytes": null,
        },
        "bound": bound(),
    })
}

fn none_read(why: Option<&str>) -> Value {
    let mut value = json!({
        "state_folder": "/h/.local/state/cctao",
        "recording": false,
        "config": {"path": "/h/.config/cctao/config.toml", "missing": false, "ignored": "unknown key `x`"},
        "savings": {
            "path": "/h/.local/state/cctao/savings.jsonl", "bytes": null, "lines": null, "last": null,
            "older_bytes": null,
        },
        "telemetry": {"path": "/h/.local/state/cctao/telemetry", "repositories": null, "bytes": null, "files": null},
        "sessions": {"path": "/h/.local/state/cctao/sessions", "files": null, "bytes": null, "oldest": null},
        "installed": {"path": "/h/.local/state/cctao/installed", "bytes": null, "lines": null, "last": null},
        "imports": {
            "path": "/h/.local/state/cctao/imports.jsonl", "bytes": null, "lines": null, "last": null,
            "older_bytes": null,
        },
        "bound": bound(),
    });
    if let Some(why) = why {
        for key in ["savings", "telemetry", "sessions", "installed", "imports"] {
            value[key]["not_read"] = json!(why);
        }
    }
    value
}

#[test]
fn state_json_given_sizes_and_lines() {
    let why = "/h/.local is a symbolic link";
    let mut sparse = all_there();
    sparse["config"]["missing"] = json!(false);
    sparse["sessions"] = json!({"path":"/h/.local/state/cctao/sessions", "files":0, "bytes":0, "oldest":null});
    sparse["savings"] = json!({
        "path":"/h/.local/state/cctao/savings.jsonl", "bytes":0, "lines":0, "last":null, "older_bytes":null
    });
    sparse["telemetry"] = json!({
        "path":"/h/.local/state/cctao/telemetry", "repositories":1, "bytes":0,
        "files":[{"path":"gone.jsonl", "bytes":null, "lines":null, "last":null, "older_bytes":null}]
    });
    let no_home_object = json!({
        "state_folder": null, "recording": false, "config": null, "savings": null, "telemetry": null,
        "sessions": null, "installed": null, "imports": null, "bound": bound(),
    });
    for (name, facts, expected) in [
        ("sparse", super::state_text_tests::sparse(), sparse),
        ("everything there", everything(), all_there()),
        ("nothing there", under_folder(Seen::Missing), none_read(None)),
        ("state folder refused", under_folder(Seen::NotRead(why.to_string())), none_read(Some(why))),
        ("no home folder", no_home(), no_home_object),
    ] {
        assert_eq!(state_json(&facts), expected, "{name}");
    }
}
