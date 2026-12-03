//! The base filters: which findings are new against a base commit (by added lines or by comparison), and the path
//! helpers they share.

mod change_rule_ids;
mod fold_added_files;
mod fold_untracked;
mod folder_from_top;
mod in_folder;
mod keep_added;
mod keep_caused;
mod line_text;
mod path_from_top;
mod pick_caused;
mod slash_joined;
mod top_and_folder;

#[cfg(test)]
mod change_rule_ids_tests;
#[cfg(test)]
mod fold_added_files_tests;
#[cfg(test)]
mod fold_untracked_tests;
#[cfg(test)]
mod folder_from_top_tests;
#[cfg(test)]
mod in_folder_tests;
#[cfg(test)]
mod keep_added_tests;
#[cfg(test)]
mod line_text_tests;
#[cfg(test)]
mod path_from_top_tests;
#[cfg(test)]
mod pick_caused_tests;
#[cfg(test)]
mod slash_joined_tests;

pub use change_rule_ids::change_rule_ids;
pub use fold_added_files::fold_added_files;
pub use keep_added::keep_added;
pub use keep_caused::keep_caused;

pub(crate) use fold_untracked::fold_untracked;
pub(crate) use top_and_folder::top_and_folder;

use folder_from_top::folder_from_top;
use in_folder::in_folder;
use line_text::line_text;
use path_from_top::path_from_top;
use pick_caused::pick_caused;
use slash_joined::slash_joined;
