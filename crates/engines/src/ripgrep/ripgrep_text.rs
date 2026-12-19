use serde_json::Value;

pub(crate) fn ripgrep_text(data: &Value) -> Option<String> {
    match (data.get("text"), data.get("bytes")) {
        (Some(Value::String(text)), None) => Some(text.clone()),
        (None, Some(Value::String(bytes))) => Some(String::from_utf8_lossy(&decode(bytes)?).into_owned()),
        _ => None,
    }
}

fn decode(encoded: &str) -> Option<Vec<u8>> {
    let digits = encoded.trim_end_matches('=');
    if encoded.len() % 4 != 0 || encoded.len() - digits.len() > 2 {
        return None;
    }
    let mut decoded = Vec::with_capacity(encoded.len() / 4 * 3);
    let mut bits = 0u16;
    let mut count = 0;
    for byte in digits.bytes() {
        let digit = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        };
        bits = (bits << 6) | u16::from(digit);
        count += 6;
        if count >= 8 {
            count -= 8;
            decoded.push((bits >> count).to_le_bytes()[0]);
            bits &= (1 << count) - 1;
        }
    }
    (bits == 0).then_some(decoded)
}
