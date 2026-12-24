// codechi:test zut
use super::rfc3339_secs::rfc3339_secs;

#[test]
fn rfc3339_secs_reads_the_utc_second() {
    let rows: [(&str, &str, Option<u64>); 25] = [
        ("epoch", "1970-01-01T00:00:00Z", Some(0)),
        ("non-midnight", "2026-11-26T08:00:00Z", Some(1_795_680_000)),
        ("leap day", "2000-02-29T00:00:00Z", Some(951_782_400)),
        ("leap day with a time", "2024-02-29T12:34:56Z", Some(1_709_210_096)),
        ("year-end second", "2023-12-31T23:59:59Z", Some(1_704_067_199)),
        ("century without a leap day", "2100-03-01T00:00:00Z", Some(4_107_542_400)),
        ("Feb 29 in a non-leap year", "2023-02-29T00:00:00Z", None),
        ("Feb 29 in a century year", "2100-02-29T00:00:00Z", None),
        ("April 31", "2026-04-31T00:00:00Z", None),
        ("day 0", "2026-01-00T00:00:00Z", None),
        ("month 13", "2026-13-01T00:00:00Z", None),
        ("month 0", "2026-00-01T00:00:00Z", None),
        ("hour 24", "2026-01-01T24:00:00Z", None),
        ("minute 60", "2026-01-01T00:60:00Z", None),
        ("second 60", "2026-01-01T00:00:60Z", None),
        ("before 1970", "1969-12-31T23:59:59Z", None),
        ("wrong date separator", "2024-01/02T00:00:00Z", None),
        ("wrong date-time separator", "2024-01-02 00:00:00Z", None),
        ("wrong time separator", "2024-01-02T00-00:00Z", None),
        ("wrong final byte", "2024-01-02T00:00:00X", None),
        ("no Z", "2026-01-01T00:00:00", None),
        ("an offset", "2026-01-01T00:00:00+00:00", None),
        ("fractional seconds", "2026-01-01T00:00:00.5Z", None),
        ("a sign in a field", "2026-+1-01T00:00:00Z", None),
        ("a date alone", "2026-01-01", None),
    ];
    for (case, text, expected) in rows {
        assert_eq!(rfc3339_secs(text), expected, "{case}");
    }
}
