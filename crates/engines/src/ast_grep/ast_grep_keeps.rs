use crate::yaml::{yaml_entries, YamlValue};
use std::path::Path;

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

pub(crate) fn ast_grep_keeps(yaml: &str, path: &Path) -> bool {
    let Ok(entries) = yaml_entries(yaml) else { return true };
    let Some(entry) = entries.iter().find(|entry| entry.path == ["language"]) else { return true };
    let (YamlValue::Plain(language) | YamlValue::Quoted(language)) = &entry.value else { return true };
    let Some(extension) = path.extension().and_then(|ext| ext.to_str()) else { return false };
    LANGUAGES.iter().any(|(names, extensions)| {
        names.iter().any(|name| name.eq_ignore_ascii_case(language)) && extensions.contains(&extension)
    })
}
