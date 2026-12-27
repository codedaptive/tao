mod append_file;
#[cfg(windows)]
mod backup_semantics;
mod checked_path;
mod copy_new;
mod create_temp;
#[cfg(windows)]
mod device_io_control;
mod disk;
mod disk_files;
mod file_error;
mod file_info_of;
mod file_kind_of;
mod folder_error;
mod is_plain_name;
mod is_reparse_point;
#[cfg(unix)]
mod link_count;
#[cfg(windows)]
#[path = "link_count_windows.rs"]
mod link_count;
mod link_to;
mod list_entries;
mod make_dir_itself;
mod make_folders;
#[cfg(windows)]
mod make_junction;
mod must_remove;
#[cfg(windows)]
mod open_entry_itself;
#[cfg(windows)]
mod open_entry_with;
#[cfg(unix)]
mod open_in_folder;
#[cfg(windows)]
#[path = "open_in_folder_windows.rs"]
mod open_in_folder;
mod open_no_follow;
mod open_regular;
#[cfg(windows)]
mod open_reparse_point;
#[cfg(unix)]
mod open_error;
#[cfg(all(windows, test))]
mod backup_semantics_tests;
#[cfg(all(windows, test))]
mod open_entry_itself_tests;
#[cfg(all(windows, test))]
mod open_entry_with_tests;
#[cfg(all(windows, test))]
mod open_reparse_point_tests;
#[cfg(test)]
mod wof_fixture;
#[cfg(all(windows, test))]
mod wof_probe;
#[cfg(all(windows, test))]
mod wof_seen;
#[cfg(all(unix, test))]
mod open_error_tests;
#[cfg(all(unix, test))]
mod open_in_folder_tests;
#[cfg(windows)]
mod opened;
mod opened_append_refusal;
#[cfg(test)]
mod opened_append_refusal_tests;
mod read_if_linked;
mod read_no_follow_in;
mod refuse_marked_new;
mod remove_entry_itself;
mod remove_temp_dir_itself;
mod remove_temp_file_itself;
mod rename_file;
mod require_folder_if_marked;
mod single_link_bytes;
mod still_linked_bytes;
mod system_clock;
mod system_clock_clock;
mod system_clock_default;
mod system_clock_new;
mod temp_entry;
mod temp_file;
mod temp_file_temp_entry;
mod temp_folder;
mod temp_folder_temp_entry;
mod temp_name;
mod unmarked;
mod wall_secs_at;
mod write_new;
mod write_new_in;
mod write_new_through;
mod write_through;

#[cfg(windows)]
pub use backup_semantics::BACKUP_SEMANTICS;
pub use disk::Disk;
pub use is_reparse_point::is_reparse_point;
#[cfg(windows)]
pub use open_reparse_point::OPEN_REPARSE_POINT;
pub use system_clock::SystemClock;

#[cfg(test)]
mod integration;
#[cfg(test)]
mod checked_path_tests;
#[cfg(test)]
mod create_temp_tests;
#[cfg(test)]
mod file_error_tests;
#[cfg(test)]
mod folder_error_tests;
#[cfg(test)]
mod is_plain_name_tests;
#[cfg(test)]
mod is_reparse_point_tests;
#[cfg(test)]
mod must_remove_tests;
#[cfg(test)]
mod read_if_linked_tests;
#[cfg(test)]
mod require_folder_if_marked_tests;
#[cfg(test)]
mod single_link_bytes_tests;
#[cfg(test)]
mod still_linked_bytes_tests;
#[cfg(test)]
mod temp_name_tests;
#[cfg(test)]
mod unmarked_tests;
#[cfg(test)]
mod wall_secs_at_tests;
#[cfg(test)]
mod write_new_through_tests;
#[cfg(test)]
mod write_through_tests;
