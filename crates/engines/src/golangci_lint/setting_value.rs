#[derive(Debug, Clone, PartialEq)]
pub(crate) enum SettingValue {
    Null,
    Bool(bool),
    Number(f64),
    Text(String),
    List(Vec<Option<String>>),
    Other,
}
