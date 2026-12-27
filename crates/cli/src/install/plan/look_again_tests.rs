// codechi:test zut
use std::path::Path;

use super::{look_again, FolderLook};
use crate::look_why::LookWhy;

const LINK: &str = "/h/.local/state is a symbolic link, not a folder cctao keeps its install record under (override: install_record_through_links)";
const REPARSE: &str = "/h/.local/state is a reparse point, not a folder cctao keeps its install record under (override: install_record_through_links)";
const NOT_FOLDER: &str = "/h/.local/state is not a folder, not a folder cctao keeps its install record under";
const CHANGED: &str =
    "/h/.local/state changed while cctao was using it, not a folder cctao keeps its install record under";

#[test]
fn look_again_keeps_the_same_folder_and_refuses_any_other() {
    use FolderLook::*;
    let rows: [(&str, FolderLook, FolderLook, Result<FolderLook, &str>); 15] = [
        ("folder now a link", Folder(Some((1, 2))), Refused(LookWhy::SymbolicLink), Err(LINK)),
        ("folder now a reparse point", Folder(None), Refused(LookWhy::ReparsePoint), Err(REPARSE)),
        ("absent now a link", Absent, Refused(LookWhy::SymbolicLink), Err(LINK)),
        ("folder now not a folder", Folder(None), Refused(LookWhy::NotAFolder), Err(NOT_FOLDER)),
        ("refused still refused", Refused(LookWhy::SymbolicLink), Refused(LookWhy::SymbolicLink), Err(LINK)),
        ("refusal reason changed", Refused(LookWhy::SymbolicLink), Refused(LookWhy::NotAFolder), Err(NOT_FOLDER)),
        ("same folder", Folder(Some((1, 2))), Folder(Some((1, 2))), Ok(Folder(Some((1, 2))))),
        ("same folder, no identity", Folder(None), Folder(None), Ok(Folder(None))),
        ("other inode", Folder(Some((1, 2))), Folder(Some((1, 3))), Err(CHANGED)),
        ("other device", Folder(Some((1, 2))), Folder(Some((4, 2))), Err(CHANGED)),
        ("folder gone", Folder(Some((1, 2))), Absent, Err(CHANGED)),
        ("still absent", Absent, Absent, Ok(Absent)),
        ("made since", Absent, Folder(Some((5, 6))), Ok(Folder(Some((5, 6))))),
        ("refused then absent", Refused(LookWhy::SymbolicLink), Absent, Err(CHANGED)),
        ("refused then a folder", Refused(LookWhy::SymbolicLink), Folder(Some((1, 2))), Err(CHANGED)),
    ];
    for (case, then, now, expected) in rows {
        let got = look_again(Path::new("/h/.local/state"), then, now);
        assert_eq!(got, expected.map_err(str::to_string), "{case}");
    }
}
