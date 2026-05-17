#![cfg(target_arch = "wasm32")]

use rosetta_date::wasm::inner::*;
use wasm_bindgen_test::*;

#[wasm_bindgen_test]
fn test_parse_date() {
    let result = parse_date("2023-10-01 15:30:00").unwrap();
    // The exact format depends on the `RosettaDateTime` Display implementation,
    // which defaults to ISO8601-like representation.
    assert!(result.contains("2023-10-01") || result.contains("2023"));
}

#[wasm_bindgen_test]
fn test_parse_date_timestamp() {
    let ts = parse_date_timestamp("2023-10-01 00:00:00Z").unwrap();
    // 1696118400 is the Unix timestamp for 2023-10-01 00:00:00 UTC
    assert_eq!(ts, 1696118400.0);
}

#[wasm_bindgen_test]
fn test_format_timestamp() {
    // Note: format_timestamp currently uses default UTC offset in its internals
    let formatted = format_timestamp(1696118400.0, "%Y-%m-%d %H:%M:%S").unwrap();
    assert_eq!(formatted, "2023-10-01 00:00:00");
}

#[wasm_bindgen_test]
fn test_time_ago() {
    // Just verifying it doesn't panic and returns a string
    let result = time_ago("2023-10-01 15:30:00").unwrap();
    assert!(!result.is_empty());
}
