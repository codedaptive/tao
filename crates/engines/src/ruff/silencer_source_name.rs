//! `SilencerSource::name`: the source's word in the report.

use super::SilencerSource;

impl SilencerSource {
    /// `"project"` or `"tao"`: the `source` value SPEC-engine-settings gives a settings_silenced entry.
    pub fn name(self) -> &'static str {
        match self {
            SilencerSource::Project => "project",
            SilencerSource::Tao => "tao",
        }
    }
}
