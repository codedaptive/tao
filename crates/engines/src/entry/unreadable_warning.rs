use crate::entry_of::entry_of;
use rules::Engine;

pub fn unreadable_warning(engine: Engine) -> Option<String> {
    let entry = entry_of(engine);
    entry.version.as_ref()?;
    Some(format!("cctao: warning: cannot read {}'s version; its findings may differ", entry.name))
}
