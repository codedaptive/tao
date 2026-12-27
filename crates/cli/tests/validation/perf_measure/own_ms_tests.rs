use super::own_ms::own_ms;

#[test]
fn own_ms_subtracts_only_a_union_within_wall_time() {
    for (elapsed, union, expected) in [
        (100.0, 40.0, Ok(60.0)),
        (50.0, 50.0, Ok(0.0)),
        (40.0, 40.5, Err("cannot measure")),
    ] {
        let actual = own_ms(elapsed, union);
        match expected {
            Ok(ms) => assert_eq!(actual, Ok(ms), "elapsed={elapsed}, union={union}"),
            Err(prefix) => {
                let error = actual.unwrap_err();
                assert!(error.starts_with(prefix) && error.contains("40.5 ms") && error.contains("40 ms"), "{error}");
            }
        }
    }
}
