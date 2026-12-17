// codechi:test rit
use super::Uses;
use crate::entry_of;
use crate::read_code_list::read_code_list;
use rules::Engine;

#[test]
fn since_versions_are_numeric_and_check_codes_are_listed() {
    let mut failures = Vec::new();
    for engine in Engine::ALL {
        let list = match engine {
            Engine::ShellCheck => Some(include_str!("../shellcheck/shellcheck_codes.txt")),
            Engine::Hadolint => Some(include_str!("../hadolint/hadolint_codes.txt")),
            _ => None,
        }
        .map(|text| read_code_list(text).unwrap());
        for row in entry_of(engine).since {
            if row.version.split('.').any(|part| part.is_empty() || !part.bytes().all(|b| b.is_ascii_digit())) {
                failures.push(format!("{engine:?} {row:?}: invalid version"));
            }
            if let (Some(list), Uses::Check(code)) = (&list, row.uses) {
                if !list.codes.contains(&code) {
                    failures.push(format!("{engine:?} {row:?}: unlisted check"));
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
