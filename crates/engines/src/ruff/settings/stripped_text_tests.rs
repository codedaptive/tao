// codechi:test zut
use super::stripped_text;
use std::path::Path;

#[test]
fn stripped_text_preserves_settings_except_silencers() {
    let rows = [
        ("lint", "line-length = 88\n[lint]\nselect = ['E']\nignore = ['E711']", false, None, Some("line-length = 88\n[lint]\nselect = ['E']")),
        ("all silencer keys", "ignore = ['E']\nextend-ignore = ['F']\nper-file-ignores = { 'a.py' = ['E'] }\nextend-per-file-ignores = { 'b.py' = ['F'] }\n[lint]\nignore = ['E']\nextend-ignore = ['F']\nper-file-ignores = { 'a.py' = ['E'] }\nextend-per-file-ignores = { 'b.py' = ['F'] }", false, None, Some("[lint]")),
        ("extend", "extend = 'cfg/base.toml'", false, Some("/t/1.toml"), Some("extend = '/t/1.toml'")),
        ("pyproject", "[project]\nname = 'example'\n[tool.ruff.lint]\nselect = ['F']\nignore = ['F401']", true, None, Some("[lint]\nselect = ['F']")),
        ("no Ruff settings", "[tool.other]\nname = 'example'", true, None, Some("")),
        ("no copy path", "extend = 'base.toml'\nline-length = 79", false, None, Some("line-length = 79")),
        ("invalid", "[lint", false, None, None),
    ];
    for (name, text, pyproject, extend, expected) in rows {
        let got = stripped_text(text, pyproject, extend.map(Path::new));
        match expected {
            Some(expected) => {
                let table: toml::Table = toml::from_str(&got.unwrap()).unwrap();
                let want: toml::Table = toml::from_str(expected).unwrap();
                assert_eq!(table, want, "{name}");
            }
            None => {
                let error = got.unwrap_err();
                assert!(error.contains("TOML parse error"), "{name}: {error}");
            }
        }
    }
}
