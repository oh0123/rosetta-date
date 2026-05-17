//! Unified date-time representation that abstracts over `time` and `chrono` backends.

use crate::error::{Result, RosettaError};
use crate::timezone::TzOffset;

/// A unified date-time type that wraps either `time::OffsetDateTime` or
/// `chrono::DateTime<FixedOffset>` depending on the enabled backend feature.
#[derive(Debug, Clone)]
pub enum RosettaDateTime {
    #[cfg(feature = "time-backend")]
    Time(time::OffsetDateTime),

    #[cfg(feature = "chrono-backend")]
    Chrono(chrono::DateTime<chrono::FixedOffset>),
}

impl PartialEq for RosettaDateTime {
    fn eq(&self, other: &Self) -> bool {
        self.timestamp() == other.timestamp()
    }
}
impl Eq for RosettaDateTime {}

impl PartialOrd for RosettaDateTime {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for RosettaDateTime {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.timestamp().cmp(&other.timestamp())
    }
}

// ── Constructors ──────────────────────────────────────────────────────

impl RosettaDateTime {
    /// Create a `RosettaDateTime` from individual components.
    pub fn from_components(
        year: i32,
        month: u8,
        day: u8,
        hour: u8,
        minute: u8,
        second: u8,
        offset: TzOffset,
    ) -> Result<Self> {
        #[cfg(feature = "time-backend")]
        {
            let date = time::Date::from_calendar_date(
                year,
                time::Month::try_from(month)
                    .map_err(|e| RosettaError::ParseError(e.to_string()))?,
                day,
            )
            .map_err(|e| RosettaError::ParseError(e.to_string()))?;

            let time_val = time::Time::from_hms(hour, minute, second)
                .map_err(|e| RosettaError::ParseError(e.to_string()))?;

            let tz = time::UtcOffset::from_whole_seconds(offset.total_seconds)
                .map_err(|e| RosettaError::TimezoneError(e.to_string()))?;

            Ok(Self::Time(
                time::PrimitiveDateTime::new(date, time_val).assume_offset(tz),
            ))
        }

        #[cfg(all(feature = "chrono-backend", not(feature = "time-backend")))]
        {
            use chrono::{DateTime, FixedOffset, NaiveDate, NaiveDateTime, NaiveTime};
            let nd = NaiveDate::from_ymd_opt(year, month as u32, day as u32)
                .ok_or_else(|| RosettaError::ParseError("Invalid date".into()))?;
            let nt = NaiveTime::from_hms_opt(hour as u32, minute as u32, second as u32)
                .ok_or_else(|| RosettaError::ParseError("Invalid time".into()))?;
            let ndt = NaiveDateTime::new(nd, nt);
            let fo = FixedOffset::east_opt(offset.total_seconds)
                .ok_or_else(|| RosettaError::TimezoneError("Invalid offset".into()))?;
            Ok(Self::Chrono(
                DateTime::<FixedOffset>::from_naive_utc_and_offset(ndt - fo, fo),
            ))
        }

        #[cfg(not(any(feature = "time-backend", feature = "chrono-backend")))]
        {
            let _ = (year, month, day, hour, minute, second, offset);
            Err(RosettaError::ParseError(
                "No backend feature enabled".into(),
            ))
        }
    }

    /// Get the current time in UTC.
    pub fn now_utc() -> Self {
        #[cfg(feature = "time-backend")]
        {
            Self::Time(time::OffsetDateTime::now_utc())
        }

        #[cfg(all(feature = "chrono-backend", not(feature = "time-backend")))]
        {
            Self::Chrono(chrono::Utc::now().fixed_offset())
        }

        #[cfg(not(any(feature = "time-backend", feature = "chrono-backend")))]
        {
            panic!("No backend feature enabled")
        }
    }
}

// ── Accessors ─────────────────────────────────────────────────────────

impl RosettaDateTime {
    /// Unix timestamp in seconds.
    pub fn timestamp(&self) -> i64 {
        match self {
            #[cfg(feature = "time-backend")]
            Self::Time(dt) => dt.unix_timestamp(),
            #[cfg(feature = "chrono-backend")]
            Self::Chrono(dt) => dt.timestamp(),
        }
    }

    pub fn year(&self) -> i32 {
        match self {
            #[cfg(feature = "time-backend")]
            Self::Time(dt) => dt.year(),
            #[cfg(feature = "chrono-backend")]
            Self::Chrono(dt) => chrono::Datelike::year(dt),
        }
    }

    /// 1-indexed month (1 = January).
    pub fn month(&self) -> u8 {
        match self {
            #[cfg(feature = "time-backend")]
            Self::Time(dt) => dt.month() as u8,
            #[cfg(feature = "chrono-backend")]
            Self::Chrono(dt) => chrono::Datelike::month(dt) as u8,
        }
    }

    /// Day of the month (1–31).
    pub fn day(&self) -> u8 {
        match self {
            #[cfg(feature = "time-backend")]
            Self::Time(dt) => dt.day(),
            #[cfg(feature = "chrono-backend")]
            Self::Chrono(dt) => chrono::Datelike::day(dt) as u8,
        }
    }

    pub fn hour(&self) -> u8 {
        match self {
            #[cfg(feature = "time-backend")]
            Self::Time(dt) => dt.hour(),
            #[cfg(feature = "chrono-backend")]
            Self::Chrono(dt) => chrono::Timelike::hour(dt) as u8,
        }
    }

    pub fn minute(&self) -> u8 {
        match self {
            #[cfg(feature = "time-backend")]
            Self::Time(dt) => dt.minute(),
            #[cfg(feature = "chrono-backend")]
            Self::Chrono(dt) => chrono::Timelike::minute(dt) as u8,
        }
    }

    pub fn second(&self) -> u8 {
        match self {
            #[cfg(feature = "time-backend")]
            Self::Time(dt) => dt.second(),
            #[cfg(feature = "chrono-backend")]
            Self::Chrono(dt) => chrono::Timelike::second(dt) as u8,
        }
    }

    /// Day of the week (0 = Monday, 6 = Sunday).
    pub fn weekday(&self) -> u8 {
        match self {
            #[cfg(feature = "time-backend")]
            Self::Time(dt) => dt.weekday().number_days_from_monday(),
            #[cfg(feature = "chrono-backend")]
            Self::Chrono(dt) => chrono::Datelike::weekday(dt).num_days_from_monday() as u8,
        }
    }

    /// UTC offset in total seconds.
    pub fn offset_seconds(&self) -> i32 {
        match self {
            #[cfg(feature = "time-backend")]
            Self::Time(dt) => dt.offset().whole_seconds(),
            #[cfg(feature = "chrono-backend")]
            Self::Chrono(dt) => {
                use chrono::Offset;
                dt.offset().fix().local_minus_utc()
            }
        }
    }

    pub fn offset(&self) -> TzOffset {
        TzOffset {
            total_seconds: self.offset_seconds(),
        }
    }
}

// ── Arithmetic ────────────────────────────────────────────────────────

impl RosettaDateTime {
    /// Add (or subtract if negative) a number of seconds.
    pub fn add_seconds(self, secs: i64) -> Self {
        match self {
            #[cfg(feature = "time-backend")]
            Self::Time(dt) => Self::Time(dt + time::Duration::seconds(secs)),
            #[cfg(feature = "chrono-backend")]
            Self::Chrono(dt) => Self::Chrono(dt + chrono::Duration::seconds(secs)),
        }
    }

    /// Add minutes.
    pub fn add_minutes(self, mins: i64) -> Self {
        self.add_seconds(mins * 60)
    }

    /// Add hours.
    pub fn add_hours(self, hrs: i64) -> Self {
        self.add_seconds(hrs * 3600)
    }

    /// Add days.
    pub fn add_days(self, days: i64) -> Self {
        self.add_seconds(days * 86400)
    }

    /// Add weeks.
    pub fn add_weeks(self, weeks: i64) -> Self {
        self.add_days(weeks * 7)
    }

    /// Approximate month addition (adds 30 days per month).
    pub fn add_months_approx(self, months: i64) -> Self {
        self.add_days(months * 30)
    }

    /// Approximate year addition (adds 365 days per year).
    pub fn add_years_approx(self, years: i64) -> Self {
        self.add_days(years * 365)
    }

    /// Convert to a different timezone offset.
    pub fn to_offset(self, new_offset: TzOffset) -> Result<Self> {
        match self {
            #[cfg(feature = "time-backend")]
            Self::Time(dt) => {
                let tz = time::UtcOffset::from_whole_seconds(new_offset.total_seconds)
                    .map_err(|e| RosettaError::TimezoneError(e.to_string()))?;
                Ok(Self::Time(dt.to_offset(tz)))
            }
            #[cfg(feature = "chrono-backend")]
            Self::Chrono(dt) => {
                let fo = chrono::FixedOffset::east_opt(new_offset.total_seconds)
                    .ok_or_else(|| RosettaError::TimezoneError("Invalid offset".into()))?;
                Ok(Self::Chrono(dt.with_timezone(&fo)))
            }
        }
    }
}

// ── Display ───────────────────────────────────────────────────────────

impl std::fmt::Display for RosettaDateTime {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // ISO 8601 representation
        write!(
            f,
            "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}{}",
            self.year(),
            self.month(),
            self.day(),
            self.hour(),
            self.minute(),
            self.second(),
            self.offset(),
        )
    }
}
