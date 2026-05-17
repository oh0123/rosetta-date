//! Formatting module: date-time output and relative-time descriptions.

use crate::datetime::RosettaDateTime;
use crate::delta::RosettaDelta;
use crate::i18n::LanguageData;

// ── Strftime-style formatting ─────────────────────────────────────────

/// Format a `RosettaDateTime` using a strftime-style format string.
///
/// Supported specifiers:
/// - `%Y` — 4-digit year
/// - `%m` — 2-digit month (01–12)
/// - `%d` — 2-digit day (01–31)
/// - `%H` — 2-digit hour in 24h (00–23)
/// - `%M` — 2-digit minute (00–59)
/// - `%S` — 2-digit second (00–59)
/// - `%z` — UTC offset (`+0800`)
/// - `%Z` — UTC offset with colon (`+08:00`)
/// - `%A` — Full weekday name (from language data, or English default)
/// - `%a` — Abbreviated weekday name
/// - `%B` — Full month name
/// - `%b` — Abbreviated month name
/// - `%p` — AM/PM
/// - `%%` — Literal `%`
pub fn format_datetime(dt: &RosettaDateTime, fmt: &str, lang: Option<&LanguageData>) -> String {
    let mut result = String::with_capacity(fmt.len() + 16);
    let mut chars = fmt.chars().peekable();

    while let Some(c) = chars.next() {
        if c == '%' {
            if let Some(&spec) = chars.peek() {
                chars.next();
                match spec {
                    'Y' => result.push_str(&format!("{:04}", dt.year())),
                    'm' => result.push_str(&format!("{:02}", dt.month())),
                    'd' => result.push_str(&format!("{:02}", dt.day())),
                    'H' => result.push_str(&format!("{:02}", dt.hour())),
                    'M' => result.push_str(&format!("{:02}", dt.minute())),
                    'S' => result.push_str(&format!("{:02}", dt.second())),
                    'z' => {
                        let off = dt.offset();
                        let sign = if off.total_seconds >= 0 { '+' } else { '-' };
                        let abs = off.total_seconds.unsigned_abs();
                        let h = abs / 3600;
                        let m = (abs % 3600) / 60;
                        result.push_str(&format!("{}{:02}{:02}", sign, h, m));
                    }
                    'Z' => {
                        result.push_str(&format!("{}", dt.offset()));
                    }
                    'A' => {
                        let wd = dt.weekday() as usize;
                        if let Some(l) = lang {
                            result.push_str(l.weekdays_long.get(wd).unwrap_or(&"?"));
                        } else {
                            let defaults = [
                                "Monday",
                                "Tuesday",
                                "Wednesday",
                                "Thursday",
                                "Friday",
                                "Saturday",
                                "Sunday",
                            ];
                            result.push_str(defaults.get(wd).unwrap_or(&"?"));
                        }
                    }
                    'a' => {
                        let wd = dt.weekday() as usize;
                        if let Some(l) = lang {
                            result.push_str(l.weekdays_short.get(wd).unwrap_or(&"?"));
                        } else {
                            let defaults = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
                            result.push_str(defaults.get(wd).unwrap_or(&"?"));
                        }
                    }
                    'B' => {
                        let mo = (dt.month() as usize).wrapping_sub(1);
                        if let Some(l) = lang {
                            result.push_str(l.months_long.get(mo).unwrap_or(&"?"));
                        } else {
                            let defaults = [
                                "January",
                                "February",
                                "March",
                                "April",
                                "May",
                                "June",
                                "July",
                                "August",
                                "September",
                                "October",
                                "November",
                                "December",
                            ];
                            result.push_str(defaults.get(mo).unwrap_or(&"?"));
                        }
                    }
                    'b' => {
                        let mo = (dt.month() as usize).wrapping_sub(1);
                        if let Some(l) = lang {
                            result.push_str(l.months_short.get(mo).unwrap_or(&"?"));
                        } else {
                            let defaults = [
                                "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep",
                                "Oct", "Nov", "Dec",
                            ];
                            result.push_str(defaults.get(mo).unwrap_or(&"?"));
                        }
                    }
                    'p' => {
                        let is_pm = dt.hour() >= 12;
                        if let Some(l) = lang {
                            if is_pm {
                                result.push_str(l.pm_indicators.first().unwrap_or(&"PM"));
                            } else {
                                result.push_str(l.am_indicators.first().unwrap_or(&"AM"));
                            }
                        } else {
                            result.push_str(if is_pm { "PM" } else { "AM" });
                        }
                    }
                    '%' => result.push('%'),
                    other => {
                        result.push('%');
                        result.push(other);
                    }
                }
            } else {
                result.push('%');
            }
        } else {
            result.push(c);
        }
    }

    result
}

// ── Relative time formatting ──────────────────────────────────────────

/// Format the time difference between `dt` and `now` as a human-readable
/// relative time string (e.g. "5 minutes ago", "3天前").
///
/// When `lang` is `None`, falls back to English-like output.
pub fn time_ago(
    dt: &RosettaDateTime,
    now: &RosettaDateTime,
    lang: Option<&LanguageData>,
) -> String {
    let delta = RosettaDelta::between(dt, now);
    let abs_secs = delta.abs_seconds();
    let is_past = delta.is_positive(); // dt is in the past relative to now

    let (value, unit_idx) = pick_dominant_unit(abs_secs);

    let unit_names_en = ["second", "minute", "hour", "day", "week", "month", "year"];

    if let Some(l) = lang {
        let unit_str = l
            .time_units
            .get(unit_idx)
            .and_then(|(_, kws)| kws.first())
            .unwrap_or(&unit_names_en[unit_idx]);

        if is_past {
            let ago = l.ago_words.first().unwrap_or(&"ago");
            // Chinese style: "3小时前"  (no space between number and unit)
            if l.code == "zh" {
                format!("{}{}{}", value, unit_str, ago)
            } else {
                let plural = if value != 1 { "s" } else { "" };
                format!("{} {}{} {}", value, unit_str, plural, ago)
            }
        } else {
            let future = l.future_words.first().unwrap_or(&"later");
            let prefix = l.future_prefix.first();
            if l.code == "zh" {
                format!("{}{}{}", value, unit_str, future)
            } else if let Some(p) = prefix {
                let plural = if value != 1 { "s" } else { "" };
                format!("{} {} {}{}", p, value, unit_str, plural)
            } else {
                let plural = if value != 1 { "s" } else { "" };
                format!("{} {}{} {}", value, unit_str, plural, future)
            }
        }
    } else {
        // English fallback
        let unit = unit_names_en[unit_idx];
        let plural = if value != 1 { "s" } else { "" };
        if is_past {
            format!("{} {}{} ago", value, unit, plural)
        } else {
            format!("in {} {}{}", value, unit, plural)
        }
    }
}

/// Pick the most significant unit for a given number of seconds.
/// Returns `(value, unit_index)` where unit_index maps to TimeUnit order:
/// 0=Second, 1=Minute, 2=Hour, 3=Day, 4=Week, 5=Month, 6=Year
fn pick_dominant_unit(abs_secs: u64) -> (u64, usize) {
    if abs_secs < 60 {
        (abs_secs, 0) // seconds
    } else if abs_secs < 3600 {
        (abs_secs / 60, 1) // minutes
    } else if abs_secs < 86400 {
        (abs_secs / 3600, 2) // hours
    } else if abs_secs < 7 * 86400 {
        (abs_secs / 86400, 3) // days
    } else if abs_secs < 30 * 86400 {
        (abs_secs / (7 * 86400), 4) // weeks
    } else if abs_secs < 365 * 86400 {
        (abs_secs / (30 * 86400), 5) // months
    } else {
        (abs_secs / (365 * 86400), 6) // years
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::timezone::TzOffset;

    #[test]
    fn test_format_strftime() {
        let dt = RosettaDateTime::from_components(2023, 3, 15, 14, 30, 45, TzOffset::from_hm(8, 0))
            .unwrap();
        assert_eq!(
            format_datetime(&dt, "%Y-%m-%d %H:%M:%S %Z", None),
            "2023-03-15 14:30:45 +08:00"
        );
        assert_eq!(format_datetime(&dt, "%Y/%m/%d", None), "2023/03/15");
    }

    #[test]
    fn test_format_weekday_month() {
        let dt = RosettaDateTime::from_components(2023, 3, 15, 14, 30, 0, TzOffset::UTC).unwrap();
        let result = format_datetime(&dt, "%A, %B %d, %Y", None);
        // 2023-03-15 is a Wednesday
        assert_eq!(result, "Wednesday, March 15, 2023");
    }

    #[test]
    fn test_time_ago_english() {
        let now = RosettaDateTime::from_components(2023, 10, 15, 12, 0, 0, TzOffset::UTC).unwrap();
        let past = now.clone().add_hours(-3);
        assert_eq!(time_ago(&past, &now, None), "3 hours ago");

        let future = now.clone().add_days(2);
        assert_eq!(time_ago(&future, &now, None), "in 2 days");
    }

    #[cfg(feature = "lang-zh")]
    #[test]
    fn test_time_ago_chinese() {
        use crate::i18n::zh::CHINESE;
        let now = RosettaDateTime::from_components(2023, 10, 15, 12, 0, 0, TzOffset::UTC).unwrap();
        let past = now.clone().add_hours(-3);
        let result = time_ago(&past, &now, Some(&CHINESE));
        assert_eq!(result, "3个小时前");
    }
}
