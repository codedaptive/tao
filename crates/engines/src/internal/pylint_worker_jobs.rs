use crate::host::Host;
use crate::pylint_ini_jobs::pylint_ini_jobs;
use crate::types::env_name_eq;
use crate::worker_argv::worker_argv;
use ports::Cmd;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use toml::de::{DeTable, DeValue};

pub(crate) fn pylint_worker_jobs(host: &Host, base: &Cmd) -> Option<OsString> {
    let name = worker_argv(&base.args, "--rcfile").0?;
    let path = rcfile(name.to_str()?, |key| {
        let matches = |name: &OsStr| env_name_eq(name, key, cfg!(windows));
        if let Some((_, value)) = base.env.iter().rev().find(|(name, _)| matches(name)) {
            return Some(value.as_os_str());
        }
        if base.env_remove.iter().any(|name| matches(name)) {
            return None;
        }
        host.ports.vars.get(key)
    })?;
    let file = if path.is_absolute() { path.clone() } else { base.cwd.as_ref()?.join(&path) };
    let text = host.ports.files.read_text(&file).ok()?;
    let jobs = if path.extension() == Some(OsStr::new("toml")) {
        toml_jobs(&text)?
    } else {
        pylint_ini_jobs(&path, &text)?
    };
    let count = jobs.trim();
    let digits = count.strip_prefix('+').unwrap_or(count);
    if digits.contains('_') && digits.split('_').all(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())) {
        return Some(digits.replace('_', "").into());
    }
    Some(count.into())
}

fn rcfile<'a>(mut text: &str, var: impl Fn(&str) -> Option<&'a OsStr>) -> Option<PathBuf> {
    let mut expanded = OsString::new();
    while let Some((prefix, rest)) = text.split_once('$') {
        expanded.push(prefix);
        let (name, tail) = if let Some(braced) = rest.strip_prefix('{') {
            braced.split_once('}').unwrap_or(("", rest))
        } else {
            rest.split_at(rest.find(|c: char| !c.is_ascii_alphanumeric() && c != '_').unwrap_or(rest.len()))
        };
        if let Some(value) = var(name) {
            expanded.push(value);
        } else {
            expanded.push("$");
            expanded.push(&rest[..rest.len() - tail.len()]);
        }
        text = tail;
    }
    expanded.push(text);
    let path = Path::new(&expanded);
    match path.strip_prefix("~") {
        Ok(relative) => Some(Path::new(var(crate::HOME_VAR)?).join(relative)),
        Err(_) => Some(expanded.into()),
    }
}

fn toml_jobs(text: &str) -> Option<String> {
    let root = DeTable::parse(text).ok()?;
    let pylint = root.get_ref().get("tool")?.get_ref().get("pylint")?.get_ref().as_table()?;
    let (_, jobs) = pylint
        .iter()
        .filter_map(|(key, value)| {
            let setting = match value.get_ref() {
                DeValue::Table(section) => section.get("jobs")?,
                _ if key.get_ref().as_ref() == "jobs" => value,
                _ => return None,
            };
            Some((key.span().start, setting.get_ref()))
        })
        .max_by_key(|(position, _)| *position)?;
    Some(count_text(jobs))
}

fn count_text(value: &DeValue<'_>) -> String {
    match value {
        DeValue::String(text) => text.to_string(),
        DeValue::Integer(number) => i128::from_str_radix(number.as_str(), number.radix())
            .map(|count| count.to_string()).unwrap_or_default(),
        DeValue::Array(items) if items.len() == 1 => count_text(items[0].get_ref()),
        _ => String::new(),
    }
}
