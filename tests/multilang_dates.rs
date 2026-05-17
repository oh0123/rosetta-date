use rosetta_date::parse;

fn check(input: &str, expected_year: i32, expected_month: u8, expected_day: u8) {
    let dt = match parse(input) {
        Ok(dt) => dt,
        Err(e) => panic!("Failed to parse '{}'. Error: {}", input, e),
    };
    assert_eq!(dt.year(), expected_year);
    assert_eq!(dt.month(), expected_month);
    assert_eq!(dt.day(), expected_day);
}

#[test]
fn test_multi_lang_dates() {
    check("29 agosto 2023", 2023, 8, 29); // Italian
    check("29 de agosto de 2023", 2023, 8, 29); // Spanish / Galician
    check("29. August 2023", 2023, 8, 29); // German
    check("30. Oktober 2024", 2024, 10, 30); // German
    check("29 août 2023", 2023, 8, 29); // French
    check("2023年8月26日", 2023, 8, 26); // Japanese / Chinese
    check("8 May 2023", 2023, 5, 8); // English
}
