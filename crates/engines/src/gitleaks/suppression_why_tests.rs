// codechi:test zut
use super::suppression_why;
use ports_fakes::FakeFiles;
use std::path::Path;

#[test]
fn suppression_why_refuses_an_allowlist_in_the_fourth_config() {
    let files = FakeFiles::new()
        .with_file("/r/f/.gitleaks.toml", "[extend]\npath = \"b.toml\"\n")
        .with_file("/r/f/b.toml", "[extend]\npath = \"c.toml\"\n")
        .with_file("/r/f/c.toml", "[extend]\npath = \"d.toml\"\n")
        .with_file("/r/f/d.toml", "[allowlist]\npaths = [\"x\"]\n");
    assert_eq!(
        suppression_why(Path::new("/r/f"), None, &files),
        Some("gitleaks config `d.toml` declares an allowlist (`allowlist`); the rule file is the only home for an exception, so cctao reads no findings under it".to_string())
    );
}
