//! Time delta calculation between two `RosettaDateTime` values.

use crate::datetime::RosettaDateTime;

/// Represents the difference between two date-times, broken down into
/// human-readable components.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RosettaDelta {
    /// Positive if `end > start`.
    pub total_seconds: i64,
    /// Approximate years component.
    pub years: i64,
    /// Approximate months component (remainder after years).
    pub months: i64,
    /// Days component (remainder after months).
    pub days: i64,
    /// Hours component.
    pub hours: i64,
    /// Minutes component.
    pub minutes: i64,
    /// Seconds component.
    pub seconds: i64,
}

impl RosettaDelta {
    /// Compute the delta from `start` to `end`.
    ///
    /// The breakdown into years/months is approximate (assumes 365-day years
    /// and 30-day months).  Total seconds is exact.
    pub fn between(start: &RosettaDateTime, end: &RosettaDateTime) -> Self {
        let total = end.timestamp() - start.timestamp();
        let abs = total.unsigned_abs();

        let years = abs / (365 * 86400);
        let rem = abs % (365 * 86400);
        let months = rem / (30 * 86400);
        let rem = rem % (30 * 86400);
        let days = rem / 86400;
        let rem = rem % 86400;
        let hours = rem / 3600;
        let rem = rem % 3600;
        let minutes = rem / 60;
        let seconds = rem % 60;

        let sign = if total >= 0 { 1i64 } else { -1i64 };

        Self {
            total_seconds: total,
            years: sign * years as i64,
            months: sign * months as i64,
            days: sign * days as i64,
            hours: sign * hours as i64,
            minutes: sign * minutes as i64,
            seconds: sign * seconds as i64,
        }
    }

    /// Total absolute seconds.
    pub fn abs_seconds(&self) -> u64 {
        self.total_seconds.unsigned_abs()
    }

    /// Is the delta representing a positive (future) direction?
    pub fn is_positive(&self) -> bool {
        self.total_seconds >= 0
    }

    /// Total complete days (truncated).
    pub fn total_days(&self) -> i64 {
        self.total_seconds / 86400
    }

    /// Total complete hours.
    pub fn total_hours(&self) -> i64 {
        self.total_seconds / 3600
    }

    /// Total complete minutes.
    pub fn total_minutes(&self) -> i64 {
        self.total_seconds / 60
    }
}

impl std::fmt::Display for RosettaDelta {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let abs = self.total_seconds.unsigned_abs();
        let sign = if self.total_seconds < 0 { "-" } else { "" };

        let d = abs / 86400;
        let h = (abs % 86400) / 3600;
        let m = (abs % 3600) / 60;
        let s = abs % 60;

        if d > 0 {
            write!(f, "{}{}d {:02}:{:02}:{:02}", sign, d, h, m, s)
        } else {
            write!(f, "{}{:02}:{:02}:{:02}", sign, h, m, s)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::timezone::TzOffset;

    #[test]
    fn test_delta_basic() {
        let a = RosettaDateTime::from_components(2023, 10, 1, 12, 0, 0, TzOffset::UTC).unwrap();
        let b = RosettaDateTime::from_components(2023, 10, 1, 14, 30, 15, TzOffset::UTC).unwrap();
        let delta = RosettaDelta::between(&a, &b);
        assert_eq!(delta.hours, 2);
        assert_eq!(delta.minutes, 30);
        assert_eq!(delta.seconds, 15);
        assert!(delta.is_positive());
    }

    #[test]
    fn test_delta_negative() {
        let a = RosettaDateTime::from_components(2023, 10, 5, 12, 0, 0, TzOffset::UTC).unwrap();
        let b = RosettaDateTime::from_components(2023, 10, 1, 12, 0, 0, TzOffset::UTC).unwrap();
        let delta = RosettaDelta::between(&a, &b);
        assert!(!delta.is_positive());
        assert_eq!(delta.total_days(), -4);
    }

    #[test]
    fn test_delta_display() {
        let a = RosettaDateTime::from_components(2023, 10, 1, 0, 0, 0, TzOffset::UTC).unwrap();
        let b = RosettaDateTime::from_components(2023, 10, 3, 5, 30, 45, TzOffset::UTC).unwrap();
        let delta = RosettaDelta::between(&a, &b);
        assert_eq!(format!("{}", delta), "2d 05:30:45");
    }
}
