// codechi:test zit
//! Tests for cut_ruff_tables.rs: literal cuts (kept text and pieces), refusals, and the round trip rule: a cut then an
//! exact put-back gives the input byte for byte.

use super::cut_piece::CutPiece;
use super::cut_ruff_tables::cut_ruff_tables;
use super::put_back_ruff_tables::put_back_ruff_tables;
use super::ruff_cut::RuffCut;

fn piece(offset: usize, bytes: &str, after: Option<&str>) -> CutPiece {
    CutPiece { offset, bytes: bytes.into(), after: after.map(Into::into) }
}

fn cut(kept: &str, pieces: Vec<CutPiece>) -> Result<Option<RuffCut>, ()> {
    Ok(Some(RuffCut { kept: kept.into(), pieces }))
}

#[test]
fn cut_ruff_tables_rows() {
    let rows: Vec<(&str, &str, Result<Option<RuffCut>, ()>)> = vec![
        (
            "ruff only",
            "[tool.ruff]\nline-length = 88\n",
            cut("", vec![piece(0, "[tool.ruff]\nline-length = 88\n", None)]),
        ),
        (
            "non-contiguous",
            "[project]\nname = \"x\"\n\n[tool.ruff]\nline-length = 88\n\n[tool.black]\nline-length = 100\n\n\
             [tool.ruff.lint]\nselect = [\"E\"]\n",
            cut(
                "[project]\nname = \"x\"\n\n[tool.black]\nline-length = 100\n\n",
                vec![
                    piece(22, "[tool.ruff]\nline-length = 88\n\n", Some("[project]")),
                    piece(84, "[tool.ruff.lint]\nselect = [\"E\"]\n", Some("[tool.black]")),
                ],
            ),
        ),
        (
            "adjacent ruff tables are one piece",
            "[tool.ruff]\na = 1\n# lint\n[tool.ruff.lint]\nb = 2\n[tool.black]\nc = 3\n",
            cut(
                "[tool.black]\nc = 3\n",
                vec![piece(0, "[tool.ruff]\na = 1\n# lint\n[tool.ruff.lint]\nb = 2\n", None)],
            ),
        ),
        (
            "comment attached to the next header",
            "[tool.ruff]\na = 1\n# ruff note\n\n# black note\n[tool.black]\nb = 2\n",
            cut("# black note\n[tool.black]\nb = 2\n", vec![piece(0, "[tool.ruff]\na = 1\n# ruff note\n\n", None)]),
        ),
        (
            "crlf",
            "[project]\r\nname = \"x\"\r\n[tool.ruff]\r\na = 1\r\n",
            cut("[project]\r\nname = \"x\"\r\n", vec![piece(23, "[tool.ruff]\r\na = 1\r\n", Some("[project]"))]),
        ),
        (
            "multi-line array line starting [",
            "[tool.ruff.lint]\nx = [\n  [1, 2],\n  [3, 4]\n]\n[tool.black]\nb = 1\n",
            cut("[tool.black]\nb = 1\n", vec![piece(0, "[tool.ruff.lint]\nx = [\n  [1, 2],\n  [3, 4]\n]\n", None)]),
        ),
        (
            "top-level keys before it",
            "name = 1\n[ tool . \"ruff\" ]\na = 1",
            cut("name = 1\n", vec![piece(9, "[ tool . \"ruff\" ]\na = 1", None)]),
        ),
        ("no ruff", "[tool.black]\nb = 1\n", Ok(None)),
        ("dotted under [tool]", "[tool]\nruff.line-length = 88\n", Err(())),
        ("dotted at the top", "tool.ruff.line-length = 88\n[tool.black]\nb = 1\n", Err(())),
        ("inline under [tool]", "[tool]\nruff = { line-length = 88 }\n", Err(())),
        ("table and dotted keys", "[tool.ruff.lint]\na = 1\n[tool]\nruff.b = 2\n", Err(())),
        ("does not parse", "[tool.ruff]\na = \n", Err(())),
    ];
    for (name, text, want) in rows {
        assert_eq!(cut_ruff_tables(text).map_err(|_| ()), want, "{name}");
    }
}

#[test]
fn cut_then_exact_put_back_round_trips() {
    let texts = [
        "[tool.ruff]\n",
        "[tool.ruff]\nline-length = 88",
        "[project]\nname = \"x\"\n\n[tool.ruff]\nline-length = 88\n\n[tool.black]\nx = 1\n\n[tool.ruff.lint]\ns = [\"E\"]\n",
        "# top\nname = 1\n\n[tool.ruff]\na = 1\n# black\n[tool.black]\nb = 2\n",
        "[project]\r\nname = \"x\"\r\n[tool.ruff]\r\na = 1\r\n[tool.ruff.lint]\r\nb = 2\r\n[tool.isort]\r\nc = 3\r\n",
        "[[tool.ruff.x]]\na = 1\n[[tool.ruff.x]]\na = 2\n[a]\n[tool.ruff.y]\nb = [\n  [1, 2],\n]\n[b]\nc = 3",
        "[tool]\nother = 1\n[ tool . \"ruff\" ] # settings\na = 'é'\n\n\n[tool.black]\n",
        "[tool.black]\nb = 1\n[tool.ruff.lint.per-file-ignores]\n\"a.py\" = [\"F401\"]\n[tool.ruff.format]\nq = 1\n",
    ];
    for text in texts {
        let cut = cut_ruff_tables(text).expect("cuts").expect("has ruff");
        assert_eq!(put_back_ruff_tables(&cut.kept, &cut.pieces, true).text, text, "{text:?}");
    }
}
