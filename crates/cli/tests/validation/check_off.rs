//! `Check::off`: records that a gate keeps the case off this platform, and why.

use crate::check::Check;

impl Check {
    /// The case is kept off this platform by a gate; `why` is the gate's reason, what the platform lacks
    /// (SPEC-platforms, Gates).
    pub fn off(&mut self, why: impl Into<String>) {
        self.off = Some(why.into());
    }
}
