// codechi:test rit
// Unix file mode: it checks the modes install sets on the binary, the skill and the record.
#[cfg(unix)]
mod end_modes;
mod harnesses;
mod placement;
mod record;
mod state_folders;
mod support;
// Unix file mode: it checks the mode of the binary's temporary file and of the placed binary.
#[cfg(unix)]
mod temp_mode;
mod uninstall;
