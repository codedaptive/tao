// codechi:test zit
use super::SilencerSource;

#[test]
fn name() {
    for (source, expected) in [(SilencerSource::Project, "project"), (SilencerSource::Tao, "tao")] {
        assert_eq!(source.name(), expected, "{source:?}");
    }
}
