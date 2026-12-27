use super::HomeSetting;

impl HomeSetting {
    pub const ALL: [Self; 3] = [
        Self::ConfigThroughLink,
        Self::InstallRecordThroughLinks,
        Self::RecordsThroughLinks,
    ];
}
