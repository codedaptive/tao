// codechi:test zut
//! Unit tests for first_refused_folder.rs: the folders `.local`, `.local/state`, `.local/state/cctao` under the home folder
//! are looked at outermost first; the first refused one gives its why and nothing past it is looked at; a folder not
//! there stops the walk with no refusal; any other error is returned.

use std::io;
use std::path::{Path, PathBuf};

use super::first_refused_folder;

/// What `look` answers for one folder, by its place in the walk.
#[derive(Clone, Copy)]
enum Answer {
    Fine,
    Refused(&'static str),
    Missing,
    Denied,
}

#[test]
fn first_refused_folder_walks_the_state_folders_outermost_first() {
    use Answer::*;
    let home = Path::new("/h");
    let local = home.join(".local");
    let state = local.join("state");
    let cctao = state.join("cctao");
    // (case, answers by folder, expected Ok value or None for an Err of PermissionDenied, folders looked at)
    let rows: Vec<(&str, [Answer; 3], Option<Option<String>>, Vec<&PathBuf>)> = vec![
        ("all fine", [Fine, Fine, Fine], Some(None), vec![&local, &state, &cctao]),
        (
            ".local a link",
            [Refused("is a symbolic link"), Fine, Fine],
            Some(Some(format!(
                "{} is a symbolic link, not a folder cctao keeps its install record under",
                local.display()
            ))),
            vec![&local],
        ),
        (
            ".local/state a link",
            [Fine, Refused("is a symbolic link"), Fine],
            Some(Some(format!(
                "{} is a symbolic link, not a folder cctao keeps its install record under",
                state.display()
            ))),
            vec![&local, &state],
        ),
        (
            ".local/state/cctao not a folder",
            [Fine, Fine, Refused("is not a folder")],
            Some(Some(format!(
                "{} is not a folder, not a folder cctao keeps its install record under",
                cctao.display()
            ))),
            vec![&local, &state, &cctao],
        ),
        ("state missing", [Fine, Missing, Refused("is not a folder")], Some(None), vec![&local, &state]),
        ("state denied", [Fine, Denied, Fine], None, vec![&local, &state]),
    ];
    for (case, answers, expected, expected_looks) in rows {
        let mut looked: Vec<PathBuf> = Vec::new();
        let mut look = |folder: &Path| {
            looked.push(folder.to_path_buf());
            match answers[looked.len() - 1] {
                Fine => Ok(None),
                Refused(what) => Ok(Some(what)),
                Missing => Err(io::Error::from(io::ErrorKind::NotFound)),
                Denied => Err(io::Error::from(io::ErrorKind::PermissionDenied)),
            }
        };
        let got = first_refused_folder(home, &cctao, &mut look);
        match expected {
            Some(value) => assert_eq!(got.ok(), Some(value), "{case}"),
            None => assert_eq!(got.err().map(|e| e.kind()), Some(io::ErrorKind::PermissionDenied), "{case}"),
        }
        assert_eq!(looked.iter().collect::<Vec<_>>(), expected_looks, "{case}");
    }
}
