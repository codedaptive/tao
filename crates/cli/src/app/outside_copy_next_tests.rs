// codechi:test zut
//! Unit tests for outside_copy_next.rs: the exact `next:` text naming the bin folder.

use std::path::Path;

use super::outside_copy_next::outside_copy_next;

#[test]
fn it_names_the_bin_folder_to_copy_cctao_exe_out_of() {
    assert_eq!(
        outside_copy_next(Path::new(r"C:\Users\u\.local\bin")),
        r"Run cctao uninstall from a copy of cctao.exe outside C:\Users\u\.local\bin."
    );
}
