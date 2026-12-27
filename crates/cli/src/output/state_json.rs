use super::{Entry, LogFacts, Seen, StateFacts};
use super::telemetry_bytes::telemetry_bytes;
use crate::home_files::utc_rfc3339;
use serde_json::{json, Map, Value};

pub(crate) fn state_json(facts: &StateFacts) -> Value {
    let bound = json!({
        "log_bytes": facts.bound.log_bytes,
        "older_files": 1,
        "keys_bytes": facts.bound.keys_bytes,
        "keys_idle_secs": facts.bound.keys_idle_secs,
    });
    let Some(kept) = &facts.kept else {
        return json!({
            "state_folder": null, "recording": false, "config": null, "overrides": null, "savings": null, "telemetry": null,
            "sessions": null, "installed": null, "imports": null, "bound": bound,
        });
    };
    let ignored = match &kept.config.seen {
        Seen::NotRead(why) => json!(why),
        _ => Value::Null,
    };
    json!({
        "state_folder": kept.folder.path.display().to_string(),
        "recording": kept.recording,
        "config": {
            "path": kept.config.path.display().to_string(),
            "missing": kept.config.seen == Seen::Missing,
            "ignored": ignored,
        },
        "overrides": {
            "in_force": kept.overrides.as_deref().unwrap_or_default(),
            "not_applied": kept.overrides.as_ref().err(),
        },
        "savings": log_json(&kept.savings),
        "telemetry": entry_json(&kept.telemetry, &["repositories", "bytes", "files"], |files| {
            json!({
                "repositories": files.len(),
                "bytes": telemetry_bytes(files),
                "files": files.iter().map(log_json).collect::<Vec<_>>(),
            })
        }),
        "sessions": entry_json(&kept.sessions, &["files", "bytes", "oldest"], |keys| {
            let oldest = keys.oldest.map(|secs| utc_rfc3339(secs).split('T').next().unwrap_or("").to_string());
            json!({"files": keys.files, "bytes": keys.bytes, "oldest": oldest})
        }),
        "installed": entry_json(&kept.installed, &["bytes", "lines", "last"], |bytes| {
            json!({"bytes": bytes, "lines": null, "last": null})
        }),
        "imports": log_json(&kept.imports),
        "bound": bound,
    })
}

/// A log file: `{"path", "bytes", "lines", "last", "older_bytes"}`.
fn log_json(log: &Entry<LogFacts>) -> Value {
    entry_json(log, &["bytes", "lines", "last", "older_bytes"], |facts| {
        let older = match facts.older {
            Seen::Read(bytes) => json!(bytes),
            _ => Value::Null,
        };
        let last = facts.last.as_ref().map(|last| json!({"time": last.time, "folder": last.folder}));
        json!({"bytes": facts.bytes, "lines": facts.lines, "last": last, "older_bytes": older})
    })
}

/// `{"path"}` and the fields `facts` gives for what was read; for what was not, each of `fields` null, and
/// `not_read` with the why when it was refused.
fn entry_json<T>(entry: &Entry<T>, fields: &[&str], facts: impl Fn(&T) -> Value) -> Value {
    let mut object = Map::new();
    object.insert("path".to_string(), json!(entry.path.display().to_string()));
    match &entry.seen {
        Seen::Read(read) => {
            if let Value::Object(read) = facts(read) {
                object.extend(read);
            }
        }
        Seen::Missing | Seen::NotRead(_) => object.extend(fields.iter().map(|field| (field.to_string(), Value::Null))),
    }
    if let Seen::NotRead(why) = &entry.seen {
        object.insert("not_read".to_string(), json!(why));
    }
    Value::Object(object)
}
