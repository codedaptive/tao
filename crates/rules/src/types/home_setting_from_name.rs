use super::HomeSetting;

impl HomeSetting {
    pub fn from_name(name: &str) -> Option<HomeSetting> {
        match name {
            "config_through_link" => Some(Self::ConfigThroughLink),
            "install_record_through_links" => Some(Self::InstallRecordThroughLinks),
            "records_through_links" => Some(Self::RecordsThroughLinks),
            _ => None,
        }
    }
}
