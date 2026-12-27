// codechi:test zut
use crate::test_json::to_json;
use crate::Counts;

#[test]
fn serializes_every_count_in_order() {
    let counts = Counts {
        findings: 1,
        errors: 2,
        warnings: 3,
        quality: 4,
        security: 5,
        silenced: 6,
        not_available: 7,
        failed: 8,
        skipped: 13,
        not_applicable: 9,
        covers_nothing: 10,
        expired: 11,
        unverified: 12,
        uncertain: 14,
    };
    assert_eq!(
        to_json(&counts),
        concat!(
            r#"{"findings":1,"errors":2,"warnings":3,"quality":4,"security":5,"silenced":6,"not_available":7,"#,
            r#""failed":8,"skipped":13,"not_applicable":9,"covers_nothing":10,"expired":11,"unverified":12,"uncertain":14}"#
        )
    );
}
