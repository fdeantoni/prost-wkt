#[cfg(not(feature = "chrono"))]
#[test]
fn timestamp_json_uses_the_protobuf_parser_without_chrono() {
    use prost_wkt_types::Timestamp;

    let parsed: Timestamp = serde_json::from_str("\"2016-12-31T23:59:60Z\"").unwrap();
    assert_eq!(
        parsed,
        Timestamp {
            seconds: 1_483_228_799,
            nanos: 0
        }
    );
    assert_eq!(
        serde_json::to_string(&parsed).unwrap(),
        "\"2016-12-31T23:59:59Z\""
    );
    assert!(serde_json::from_str::<Timestamp>("\"1970-01-01T00:00:00-00:00\"").is_err());
    assert_eq!(
        serde_json::from_str::<Timestamp>("\"1970-01-01T00:00:00\"").unwrap(),
        Timestamp {
            seconds: 0,
            nanos: 0
        }
    );
}

#[test]
fn timestamp_json_preserves_offsets_precision_and_calendar_boundaries() {
    use prost_wkt_types::Timestamp;

    let parsed: Vec<Timestamp> = serde_json::from_str(
        r#"["1970-01-01T00:00:00Z","1970-01-01T00:00:00.123Z","1970-01-01T01:00:00.000001+01:00","1969-12-31T23:59:59.999999999Z","0001-01-01T00:00:00Z","9999-12-31T23:59:59.999999999Z"]"#,
    ).unwrap();
    assert_eq!(
        parsed,
        vec![
            Timestamp {
                seconds: 0,
                nanos: 0
            },
            Timestamp {
                seconds: 0,
                nanos: 123_000_000
            },
            Timestamp {
                seconds: 0,
                nanos: 1_000
            },
            Timestamp {
                seconds: -1,
                nanos: 999_999_999
            },
            Timestamp {
                seconds: -62_135_596_800,
                nanos: 0
            },
            Timestamp {
                seconds: 253_402_300_799,
                nanos: 999_999_999
            },
        ]
    );
    assert_eq!(
        serde_json::to_string(&parsed).unwrap(),
        r#"["1970-01-01T00:00:00Z","1970-01-01T00:00:00.123Z","1970-01-01T00:00:00.000001Z","1969-12-31T23:59:59.999999999Z","0001-01-01T00:00:00Z","9999-12-31T23:59:59.999999999Z"]"#
    );
    assert!(serde_json::from_str::<Timestamp>(r#""2025-02-30T00:00:00Z""#).is_err());
}

#[cfg(feature = "chrono")]
#[test]
fn default_timestamp_json_preserves_chrono_leap_seconds() {
    use prost_wkt_types::Timestamp;

    let parsed: Timestamp = serde_json::from_str("\"2016-12-31T23:59:60Z\"").unwrap();
    assert_eq!(
        parsed,
        Timestamp {
            seconds: 1_483_228_799,
            nanos: 1_000_000_000
        }
    );
    assert_eq!(
        serde_json::from_str::<Timestamp>("\"1970-01-01T00:00:00-00:00\"").unwrap(),
        Timestamp {
            seconds: 0,
            nanos: 0
        }
    );
    assert!(serde_json::from_str::<Timestamp>("\"1970-01-01T00:00:00\"").is_err());
}
