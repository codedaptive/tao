use super::RuleExtensions;
use crate::yaml::{yaml_entries, YamlValue};

const LANGUAGES: &[(&[&str], &[&str])] = &[
    (&["bash"], &["bash", "bats", "cgi", "command", "env", "fcgi", "ksh", "sh", "tmux", "tool", "zsh"]),
    (&["c"], &["c", "h"]),
    (&["cpp", "cc", "c++", "cxx"], &["cc", "hpp", "cpp", "c++", "hh", "cxx", "cu", "ino"]),
    (&["csharp", "cs"], &["cs"]),
    (&["css"], &["css", "scss"]),
    (&["elixir", "ex"], &["ex", "exs"]),
    (&["go", "golang"], &["go"]),
    (&["haskell", "hs"], &["hs"]),
    (&["hcl"], &["hcl"]),
    (&["html"], &["html", "htm", "xhtml"]),
    (&["java"], &["java"]),
    (&["javascript", "js", "jsx"], &["cjs", "js", "mjs", "jsx"]),
    (&["json"], &["json"]),
    (&["kotlin", "kt"], &["kt", "ktm", "kts"]),
    (&["lua"], &["lua"]),
    (&["nix"], &["nix"]),
    (&["php"], &["php"]),
    (&["python", "py"], &["py", "py3", "pyi", "bzl"]),
    (&["ruby", "rb"], &["rb", "rbw", "gemspec"]),
    (&["rust", "rs"], &["rs"]),
    (&["scala"], &["scala", "sc", "sbt"]),
    (&["solidity", "sol"], &["sol"]),
    (&["swift"], &["swift"]),
    (&["typescript", "ts"], &["ts", "cts", "mts"]),
    (&["tsx"], &["tsx"]),
    (&["yaml", "yml"], &["yaml", "yml"]),
];

impl RuleExtensions {
    pub(crate) fn of(yaml: &str) -> RuleExtensions {
        let lines: Vec<_> = yaml.lines().collect();
        let mut extensions = Vec::new();
        for document in lines.split(|line| document_marker(line)) {
            if document.iter().all(|line| line.trim().is_empty() || line.trim_start().starts_with('#')) {
                continue;
            }
            let Some(list) = language_extensions(&document.join("\n")) else { return Self(None) };
            for &extension in list {
                if !extensions.contains(&extension) {
                    extensions.push(extension);
                }
            }
        }
        Self((!extensions.is_empty()).then_some(extensions))
    }
}

fn document_marker(line: &str) -> bool {
    let Some(rest) = line.strip_prefix("---") else { return false };
    rest.trim_start().is_empty() || rest.trim_start().starts_with('#')
}

fn language_extensions(document: &str) -> Option<&'static [&'static str]> {
    let entries = yaml_entries(document).ok()?;
    let entry = entries.iter().find(|entry| entry.path == ["language"])?;
    let (YamlValue::Plain(language) | YamlValue::Quoted(language)) = &entry.value else { return None };
    LANGUAGES.iter().find_map(|(names, extensions)| {
        names.iter().any(|name| name.eq_ignore_ascii_case(language)).then_some(*extensions)
    })
}
