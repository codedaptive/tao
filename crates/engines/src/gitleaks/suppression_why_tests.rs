// codechi:test zut
use super::suppression_why;
use ports_fakes::FakeFiles;
use std::path::Path;

#[test]
fn suppression_why_cases() {
    let chain = FakeFiles::new()
        .with_file("/r/f/.gitleaks.toml", "[extend]\npath = \"b.toml\"\n")
        .with_file("/r/f/b.toml", "[extend]\npath = \"c.toml\"\n")
        .with_file("/r/f/c.toml", "[extend]\npath = \"d.toml\"\n")
        .with_file("/r/f/d.toml", "[allowlist]\npaths = [\"x\"]\n");
    let config_and_ignore = FakeFiles::new()
        .with_file("/r/f/.gitleaks.toml", "[allowlist]\npaths = [\"x\"]\n")
        .with_file("/r/f/.gitleaksignore", "config.py:aws-access-token:1\n");
    for (label, files, expected) in [
        (
            "allowlist in the fourth config",
            chain,
            "gitleaks config `d.toml` declares an allowlist (`allowlist`); the rule file is the only home for an exception, so cctao reads no findings under it",
        ),
        (
            "config refusal before ignore entries",
            config_and_ignore,
            "gitleaks config `.gitleaks.toml` declares an allowlist (`allowlist`); the rule file is the only home for an exception, so cctao reads no findings under it",
        ),
    ] {
        assert_eq!(suppression_why(Path::new("/r/f"), None, &files), Some(expected.to_string()), "{label}");
    }
}
