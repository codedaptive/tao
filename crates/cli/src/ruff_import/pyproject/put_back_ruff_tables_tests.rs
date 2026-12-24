// codechi:test zut

use super::cut_piece::CutPiece;
use super::put_back::PutBack;
use super::put_back_ruff_tables::put_back_ruff_tables;

fn piece(offset: usize, bytes: &str, after: Option<&str>) -> CutPiece {
    CutPiece { offset, bytes: bytes.into(), after: after.map(Into::into) }
}

#[test]
fn put_back_ruff_tables_rows() {
    let two = vec![
        piece(22, "[tool.ruff]\nline-length = 88\n\n", Some("[project]")),
        piece(84, "[tool.ruff.lint]\nselect = [\"E\"]\n", Some("[tool.black]")),
    ];
    let one = |after: Option<&str>| vec![piece(0, "[tool.ruff]\na = 1\n", after)];
    let rows: Vec<(&str, &str, Vec<CutPiece>, bool, &str, Vec<&str>)> = vec![
        (
            "exact",
            "[project]\nname = \"x\"\n\n[tool.black]\nline-length = 100\n\n",
            two.clone(),
            true,
            "[project]\nname = \"x\"\n\n[tool.ruff]\nline-length = 88\n\n[tool.black]\nline-length = 100\n\n\
             [tool.ruff.lint]\nselect = [\"E\"]\n",
            vec![],
        ),
        (
            "exact: pieces given out of offset order",
            "[project]\nname = \"x\"\n\n[tool.black]\nline-length = 100\n\n",
            two.iter().rev().cloned().collect(),
            true,
            "[project]\nname = \"x\"\n\n[tool.ruff]\nline-length = 88\n\n[tool.black]\nline-length = 100\n\n\
             [tool.ruff.lint]\nselect = [\"E\"]\n",
            vec![],
        ),
        (
            "changed: no after and no table goes at the end",
            "name = 1\n",
            one(None),
            false,
            "name = 1\n[tool.ruff]\na = 1\n",
            vec!["put [tool.ruff] back at the end"],
        ),
        (
            "changed: after the last table",
            "[a]\nx = 1\n",
            one(Some("[a]")),
            false,
            "[a]\nx = 1\n[tool.ruff]\na = 1\n",
            vec!["put [tool.ruff] back after [a]"],
        ),
        (
            "changed: after the preceding tables",
            "[project]\nname = \"y\"\n\n[tool.black]\nline-length = 100\n\n# isort\n[tool.isort]\nz = 1\n",
            two,
            false,
            "[project]\nname = \"y\"\n\n[tool.ruff]\nline-length = 88\n\n[tool.black]\nline-length = 100\n\n\
             [tool.ruff.lint]\nselect = [\"E\"]\n# isort\n[tool.isort]\nz = 1\n",
            vec!["put [tool.ruff] back after [project]", "put [tool.ruff.lint] back after [tool.black]"],
        ),
        (
            "changed: before the first table",
            "name = 1\n# black\n[tool.black]\nb = 2\n",
            one(None),
            false,
            "name = 1\n[tool.ruff]\na = 1\n# black\n[tool.black]\nb = 2\n",
            vec!["put [tool.ruff] back before the first table"],
        ),
        (
            "changed: at the end, the table gone",
            "[project]\nn = 1",
            one(Some("[tool.black]")),
            false,
            "[project]\nn = 1\n[tool.ruff]\na = 1\n",
            vec!["put [tool.ruff] back at the end: [tool.black] is gone"],
        ),
        (
            "changed: crlf ending added",
            "[project]\r\nn = 1",
            vec![piece(0, "[tool.ruff]\r\na = 1\r\n", Some("[tool.black]"))],
            false,
            "[project]\r\nn = 1\r\n[tool.ruff]\r\na = 1\r\n",
            vec!["put [tool.ruff] back at the end: [tool.black] is gone"],
        ),
        (
            "changed: a piece without an ending put before text",
            "[tool.black]\nb = 2\n[tool.isort]\nc = 3\n",
            vec![piece(19, "[tool.ruff]\na = 1", Some("[tool.black]"))],
            false,
            "[tool.black]\nb = 2\n[tool.ruff]\na = 1\n[tool.isort]\nc = 3\n",
            vec!["put [tool.ruff] back after [tool.black]"],
        ),
    ];
    for (name, now, pieces, exact, text, said) in rows {
        let want = PutBack { text: text.into(), said: said.into_iter().map(Into::into).collect() };
        assert_eq!(put_back_ruff_tables(now, &pieces, exact), want, "{name}");
    }
}
