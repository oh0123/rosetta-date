//! Edge case and extreme condition tests.

use rosetta_date::*;

// ────────────────────────────────────────────────────────────────────────
// 1. Timezone Crossover (Local Time vs UTC Time)
// ────────────────────────────────────────────────────────────────────────
#[test]
fn test_timezone_crossover_local_components() {
    // 2023-01-01 02:00:00+08:00
    // This is 2022-12-31 18:00:00 in UTC.
    // Our accessors (year, month, day, hour) should return the LOCAL time components to match the user's string.
    let dt = parse("2023-01-01T02:00:00+08:00").unwrap();

    assert_eq!(dt.year(), 2023);
    assert_eq!(dt.month(), 1);
    assert_eq!(dt.day(), 1);
    assert_eq!(dt.hour(), 2);

    // Check if the timestamp correctly maps to the UTC equivalent
    // 2022-12-31T18:00:00Z Unix Timestamp is 1672509600
    assert_eq!(dt.timestamp(), 1672509600);
}

#[test]
fn test_extreme_timezones() {
    // Kiribati (+14:00)
    let dt_kiribati = parse("2024-01-01T00:00:00+14:00").unwrap();
    assert_eq!(dt_kiribati.offset_seconds(), 14 * 3600);

    // Baker Island (-12:00)
    let dt_baker = parse("2023-12-31T10:00:00-12:00").unwrap();
    assert_eq!(dt_baker.offset_seconds(), -12 * 3600);

    // Non-standard minute offsets (e.g., +05:45 Nepal)
    let dt_nepal = parse("2023-10-10T12:00:00+0545").unwrap();
    assert_eq!(dt_nepal.offset_seconds(), 5 * 3600 + 45 * 60);
}

// ────────────────────────────────────────────────────────────────────────
// 2. Leap Years and Invalid Dates
// ────────────────────────────────────────────────────────────────────────
#[test]
fn test_leap_year_valid() {
    // 2024 is a leap year, so Feb 29 is valid
    let dt = parse("2024-02-29").unwrap();
    assert_eq!(dt.year(), 2024);
    assert_eq!(dt.month(), 2);
    assert_eq!(dt.day(), 29);
}

#[test]
fn test_leap_year_invalid() {
    // 2023 is NOT a leap year. Feb 29 should gracefully fail.
    let res = parse("2023-02-29");
    assert!(
        res.is_err(),
        "Invalid date 2023-02-29 should return an Error, not panic"
    );
}

// ────────────────────────────────────────────────────────────────────────
// 3. Month/Year boundary crossings in relative time
// ────────────────────────────────────────────────────────────────────────
#[test]
fn test_relative_time_boundary_crossing() {
    // Base: 2023-03-01 12:00:00 UTC
    let base = RosettaDateTime::from_components(2023, 3, 1, 12, 0, 0, TzOffset::UTC).unwrap();
    let opts = ParseOptions {
        base_time: Some(base),
        ..Default::default()
    };

    // "1 day ago" should cross back into February (a 28-day month in 2023)
    let dt_past = parse_with_options("1 day ago", &opts).unwrap();
    assert_eq!(dt_past.year(), 2023);
    assert_eq!(dt_past.month(), 2);
    assert_eq!(dt_past.day(), 28);

    // Base: 2024-01-01 12:00:00 UTC (New Year's Day)
    let base_ny = RosettaDateTime::from_components(2024, 1, 1, 12, 0, 0, TzOffset::UTC).unwrap();
    let opts_ny = ParseOptions {
        base_time: Some(base_ny),
        ..Default::default()
    };

    // "2 days ago" should cross back into the previous year (2023-12-30)
    let dt_past_year = parse_with_options("2 days ago", &opts_ny).unwrap();
    assert_eq!(dt_past_year.year(), 2023);
    assert_eq!(dt_past_year.month(), 12);
    assert_eq!(dt_past_year.day(), 30);
}

// ────────────────────────────────────────────────────────────────────────
// 4. Dirty / Malformed NLP Strings
// ────────────────────────────────────────────────────────────────────────
#[test]
fn test_messy_nlp_spacing_and_case() {
    #[cfg(feature = "lang-en")]
    {
        // Lots of spaces, tabs, uppercase
        let dt = parse("  15   oCtObEr    2020  ").unwrap();
        assert_eq!(dt.year(), 2020);
        assert_eq!(dt.month(), 10);
        assert_eq!(dt.day(), 15);

        // Relative time with weird spaces
        let base = RosettaDateTime::from_components(2020, 10, 15, 12, 0, 0, TzOffset::UTC).unwrap();
        let opts = ParseOptions {
            base_time: Some(base),
            ..Default::default()
        };
        let rel_dt = parse_with_options("   3   dAyS      aGo   ", &opts).unwrap();
        assert_eq!(rel_dt.day(), 12);
    }
}

#[test]
fn test_invalid_nlp_missing_numbers() {
    #[cfg(all(feature = "lang-en", not(feature = "all-languages")))]
    {
        // "hours ago" has a unit and direction but no number. Should not panic.
        let res = parse("hours ago");
        assert!(
            res.is_err(),
            "String missing a number should fail parsing gracefully, but returned {:?}",
            res
        );
    }
}
