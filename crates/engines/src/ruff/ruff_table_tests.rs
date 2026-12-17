// codechi:test zut
use super::ruff_table;

#[test]
fn ruff_table_reads_the_correct_table() {
    let rows = [
        ("plain", "select = ['E']", false, Some("select = ['E']")),
        ("pyproject", "[tool.ruff]\nselect = ['E']", true, Some("select = ['E']")),
        ("lint only", "[tool.ruff.lint]\nselect = ['F']", true, Some("[lint]\nselect = ['F']")),
        ("no ruff", "[tool.other]\na = 1", true, None),
        ("tool not table", "tool = 1", true, None),
        ("ruff not table", "[tool]\nruff = 1", true, None),
    ];
    for (name, text, pyproject, expected) in rows {
        let expected = expected.map(|s| toml::from_str::<toml::Table>(s).unwrap());
        assert_eq!(ruff_table(text, pyproject).unwrap(), expected, "{name}");
    }
    assert!(ruff_table("[broken", false).is_err(), "invalid TOML");
}
