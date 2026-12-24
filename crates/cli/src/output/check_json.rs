use report::Report;
use serde_json::Value;

pub fn check_json(report: &Report, exit: u8, next: &str) -> Value {
    let mut object = serde_json::to_value(report).expect("a Report serializes to a JSON object with string keys");
    object["exit"] = Value::from(exit);
    object["next"] = Value::from(next);
    object
}
