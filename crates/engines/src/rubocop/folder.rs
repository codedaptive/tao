/// The rule's folder, absolute on the host's platform.
pub(super) const FOLDER: &str = if cfg!(windows) { "C:/w/rb" } else { "/w/rb" };
