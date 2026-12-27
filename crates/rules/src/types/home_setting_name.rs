use super::HomeSetting;

impl HomeSetting {
    pub const fn name(self) -> &'static str {
        match self {
            Self::ConfigThroughLink => "config_through_link",
            Self::InstallRecordThroughLinks => "install_record_through_links",
            Self::RecordsThroughLinks => "records_through_links",
        }
    }
}
