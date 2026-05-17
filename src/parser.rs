//! Main parsing orchestrator: combines format-based, heuristic, and NLP parsing.

use crate::datetime::RosettaDateTime;
use crate::error::{Result, RosettaError};
use crate::i18n::LanguageData;
use crate::timezone::{self, TzOffset};

/// Options that control the parsing behaviour.
#[derive(Debug, Clone)]
pub struct ParseOptions {
    /// Explicit format strings to try first (strftime for chrono, `time` syntax
    /// for the `time` backend).
    pub formats: Vec<String>,
    /// Languages to try for NLP parsing.  `None` means auto-detect / try all.
    pub languages: Option<Vec<&'static LanguageData>>,
    /// Default timezone when none is found in the input string.
    pub default_tz: TzOffset,
    /// Base time for resolving relative expressions.  `None` → use current time.
    pub base_time: Option<RosettaDateTime>,
}

impl Default for ParseOptions {
    fn default() -> Self {
        Self {
            formats: vec![],
            languages: None,
            default_tz: TzOffset::UTC,
            base_time: None,
        }
    }
}

// ── Public entry points ───────────────────────────────────────────────

/// Parse a date string with default options.
pub fn parse(input: &str) -> Result<RosettaDateTime> {
    parse_with_options(input, &ParseOptions::default())
}

/// Parse a date string with the given options.
pub fn parse_with_options(input: &str, options: &ParseOptions) -> Result<RosettaDateTime> {
    let input = input.trim();

    // 1. Try explicit format strings supplied by the user.
    for fmt in &options.formats {
        if let Ok(dt) = parse_with_format(input, fmt, &options.default_tz) {
            return Ok(dt);
        }
    }

    // 2. Try well-known standard formats (ISO 8601, RFC 2822 / 3339, …)
    if let Ok(dt) = try_standard_formats(input, &options.default_tz) {
        return Ok(dt);
    }

    // 3. Try dateparser specific extensive manual formats
    if let Ok(dt) = crate::dateparser::try_parse(input, &options.default_tz) {
        return Ok(dt);
    }

    // 4. Try heuristic common patterns.
    if let Ok(dt) = try_heuristic_patterns(input, &options.default_tz) {
        return Ok(dt);
    }

    // 4. Try NLP / natural-language parsing.
    let base = options
        .base_time
        .clone()
        .unwrap_or_else(RosettaDateTime::now_utc);

    let lang_refs: Option<Vec<&LanguageData>> = options.languages.clone();

    crate::nlp::parse_nlp(input, &base, lang_refs.as_deref())
}

// ── Standard formats ──────────────────────────────────────────────────

fn try_standard_formats(input: &str, _default_tz: &TzOffset) -> Result<RosettaDateTime> {
    #[cfg(feature = "time-backend")]
    {
        use time::format_description::well_known::{Iso8601, Rfc2822, Rfc3339};

        // RFC 3339: "2023-10-15T12:30:45+08:00"
        if let Ok(dt) = time::OffsetDateTime::parse(input, &Rfc3339) {
            return Ok(RosettaDateTime::Time(dt));
        }
        // ISO 8601
        if let Ok(dt) = time::OffsetDateTime::parse(input, &Iso8601::DEFAULT) {
            return Ok(RosettaDateTime::Time(dt));
        }
        // RFC 2822: "Sun, 15 Oct 2023 12:30:45 +0800"
        if let Ok(dt) = time::OffsetDateTime::parse(input, &Rfc2822) {
            return Ok(RosettaDateTime::Time(dt));
        }
    }

    #[cfg(all(feature = "chrono-backend", not(feature = "time-backend")))]
    {
        // RFC 3339
        if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(input) {
            return Ok(RosettaDateTime::Chrono(dt));
        }
        // RFC 2822
        if let Ok(dt) = chrono::DateTime::parse_from_rfc2822(input) {
            return Ok(RosettaDateTime::Chrono(dt));
        }
    }

    Err(RosettaError::ParseError(
        "No standard format matched".into(),
    ))
}

// ── Heuristic patterns ────────────────────────────────────────────────

/// A curated list of common date/time patterns to try.
fn try_heuristic_patterns(input: &str, default_tz: &TzOffset) -> Result<RosettaDateTime> {
    // Extract trailing timezone if present
    let (date_part, offset) =
        timezone::extract_trailing_timezone(input).unwrap_or((input, *default_tz));

    // Try to parse the date_part with common patterns
    if let Some(dt) = try_common_date_patterns(date_part, &offset) {
        return Ok(dt);
    }

    Err(RosettaError::ParseError(
        "No heuristic pattern matched".into(),
    ))
}

fn try_common_date_patterns(input: &str, offset: &TzOffset) -> Option<RosettaDateTime> {
    let s = input.trim();

    // Normalise separators: treat '/' and '.' as '-' for initial matching
    let normalised: String = s
        .chars()
        .map(|c| match c {
            '/' | '.' => '-',
            _ => c,
        })
        .collect();

    // Split into tokens by whitespace – we expect at most a date part and a time part.
    let parts: Vec<&str> = normalised.split_whitespace().collect();

    let (date_str, time_str) = match parts.len() {
        1 => {
            // Could be date-only or dateTimeSeparated
            if parts[0].contains('T') {
                let dt_parts: Vec<&str> = parts[0].splitn(2, 'T').collect();
                (dt_parts[0], dt_parts.get(1).copied())
            } else {
                (parts[0], None)
            }
        }
        2 => (parts[0], Some(parts[1])),
        _ => return None,
    };

    // Parse date components
    let date_components: Vec<&str> = date_str.split('-').collect();
    let (year, month, day) = match date_components.len() {
        3 => {
            let a: i32 = date_components[0].parse().ok()?;
            let b: u32 = date_components[1].parse().ok()?;
            let c: u32 = date_components[2].parse().ok()?;

            if a > 31 {
                // YMD
                (a, b as u8, c as u8)
            } else if c > 31 {
                // MDY or DMY with 4-digit year at end
                if a > 12 {
                    // DMY
                    (c as i32, b as u8, a as u8)
                } else {
                    // MDY
                    (c as i32, a as u8, b as u8)
                }
            } else {
                // Ambiguous, assume YMD if first >= 100
                if a >= 100 {
                    (a, b as u8, c as u8)
                } else {
                    // Assume MDY for 2-digit year
                    let year = if a < 100 { a + 2000 } else { a };
                    (year, b as u8, c as u8)
                }
            }
        }
        _ => return None,
    };

    // Parse time components
    let (hour, minute, second) = if let Some(ts) = time_str {
        let time_parts: Vec<&str> = ts.split(':').collect();
        match time_parts.len() {
            2 => {
                let h: u8 = time_parts[0].parse().ok()?;
                let m: u8 = time_parts[1].parse().ok()?;
                (h, m, 0u8)
            }
            3 => {
                let h: u8 = time_parts[0].parse().ok()?;
                let m: u8 = time_parts[1].parse().ok()?;
                // Handle fractional seconds: "45.123" → 45
                let sec_str = time_parts[2].split('.').next()?;
                let s: u8 = sec_str.parse().ok()?;
                (h, m, s)
            }
            _ => (0, 0, 0),
        }
    } else {
        (0, 0, 0)
    };

    RosettaDateTime::from_components(year, month, day, hour, minute, second, *offset).ok()
}

// ── Format-based parsing (user-supplied format) ───────────────────────

fn parse_with_format(input: &str, format: &str, default_tz: &TzOffset) -> Result<RosettaDateTime> {
    #[cfg(feature = "time-backend")]
    {
        let format_desc = time::format_description::parse(format)
            .map_err(|e| RosettaError::FormatError(e.to_string()))?;

        let tz = time::UtcOffset::from_whole_seconds(default_tz.total_seconds)
            .map_err(|e| RosettaError::TimezoneError(e.to_string()))?;

        let dt = time::OffsetDateTime::parse(input, &format_desc)
            .or_else(|_| {
                time::PrimitiveDateTime::parse(input, &format_desc).map(|p| p.assume_offset(tz))
            })
            .or_else(|_| {
                time::Date::parse(input, &format_desc)
                    .map(|d| d.with_hms(0, 0, 0).unwrap().assume_offset(tz))
            })
            .map_err(|e| RosettaError::ParseError(e.to_string()))?;

        return Ok(RosettaDateTime::Time(dt));
    }

    #[cfg(all(feature = "chrono-backend", not(feature = "time-backend")))]
    {
        use chrono::{DateTime, FixedOffset, NaiveDate, NaiveDateTime};
        let fo = FixedOffset::east_opt(default_tz.total_seconds)
            .ok_or_else(|| RosettaError::TimezoneError("Invalid offset".into()))?;

        let dt = DateTime::parse_from_str(input, format)
            .or_else(|_| {
                NaiveDateTime::parse_from_str(input, format)
                    .map(|nd| DateTime::<FixedOffset>::from_naive_utc_and_offset(nd, fo))
            })
            .or_else(|_| {
                NaiveDate::parse_from_str(input, format).map(|nd| {
                    DateTime::<FixedOffset>::from_naive_utc_and_offset(
                        nd.and_hms_opt(0, 0, 0).unwrap(),
                        fo,
                    )
                })
            })
            .map_err(|e| RosettaError::ParseError(e.to_string()))?;

        return Ok(RosettaDateTime::Chrono(dt));
    }

    #[allow(unreachable_code)]
    Err(RosettaError::ParseError("No backend enabled".into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_rfc3339() {
        let result = parse("2023-10-15T12:30:45+08:00");
        assert!(result.is_ok(), "Failed: {:?}", result);
        let dt = result.unwrap();
        assert_eq!(dt.year(), 2023);
        assert_eq!(dt.month(), 10);
        assert_eq!(dt.day(), 15);
        assert_eq!(dt.hour(), 12);
    }

    #[test]
    fn test_parse_date_only() {
        let result = parse("2023-10-15");
        assert!(result.is_ok(), "Failed: {:?}", result);
        let dt = result.unwrap();
        assert_eq!(dt.year(), 2023);
        assert_eq!(dt.month(), 10);
        assert_eq!(dt.day(), 15);
    }

    #[test]
    fn test_parse_datetime_space() {
        let result = parse("2023-10-15 14:30:45");
        assert!(result.is_ok(), "Failed: {:?}", result);
        let dt = result.unwrap();
        assert_eq!(dt.hour(), 14);
        assert_eq!(dt.minute(), 30);
    }

    #[test]
    fn test_parse_slash_format() {
        let result = parse("2023/10/15 08:00:00");
        assert!(result.is_ok(), "Failed: {:?}", result);
        let dt = result.unwrap();
        assert_eq!(dt.year(), 2023);
        assert_eq!(dt.month(), 10);
    }

    #[test]
    fn test_parse_with_tz_suffix() {
        let result = parse("2023-10-15 12:30:00 PST");
        assert!(result.is_ok(), "Failed: {:?}", result);
        let dt = result.unwrap();
        assert_eq!(dt.offset_seconds(), -28800);
    }

    #[cfg(feature = "lang-en")]
    #[test]
    fn test_parse_nlp_yesterday() {
        let result = parse("yesterday");
        assert!(result.is_ok(), "Failed to parse 'yesterday': {:?}", result);
    }

    #[cfg(feature = "lang-en")]
    #[test]
    fn test_parse_nlp_3_hours_ago() {
        let result = parse("3 hours ago");
        assert!(
            result.is_ok(),
            "Failed to parse '3 hours ago': {:?}",
            result
        );
    }

    #[cfg(feature = "lang-zh")]
    #[test]
    fn test_parse_nlp_chinese() {
        let result = parse("昨天");
        assert!(result.is_ok(), "Failed to parse '昨天': {:?}", result);
    }
}
