//! English language data for date parsing and formatting.

use super::*;

pub static ENGLISH: LanguageData = LanguageData {
    code: "en",
    name: "English",

    months_long: &[
        "january",
        "february",
        "march",
        "april",
        "may",
        "june",
        "july",
        "august",
        "september",
        "october",
        "november",
        "december",
    ],
    months_short: &[
        "jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec",
    ],

    weekdays_long: &[
        "monday",
        "tuesday",
        "wednesday",
        "thursday",
        "friday",
        "saturday",
        "sunday",
    ],
    weekdays_short: &["mon", "tue", "wed", "thu", "fri", "sat", "sun"],

    am_indicators: &["am", "a.m.", "a.m"],
    pm_indicators: &["pm", "p.m.", "p.m"],

    ago_words: &["ago"],
    future_words: &["from now", "later", "hence"],
    future_prefix: &["in"],
    past_prefix: &[],

    special_words: &[
        (SpecialWord::Now, &["now", "right now", "just now"]),
        (SpecialWord::Yesterday, &["yesterday"]),
        (SpecialWord::Today, &["today"]),
        (SpecialWord::Tomorrow, &["tomorrow"]),
        (SpecialWord::DayBeforeYesterday, &["day before yesterday"]),
        (SpecialWord::DayAfterTomorrow, &["day after tomorrow"]),
    ],

    last_words: &["last", "previous", "past"],
    next_words: &["next", "coming"],
    this_words: &["this", "current"],

    time_units: &[
        (TimeUnit::Second, &["seconds", "second", "secs", "sec"]),
        (TimeUnit::Minute, &["minutes", "minute", "mins", "min"]),
        (TimeUnit::Hour, &["hours", "hour", "hrs", "hr"]),
        (TimeUnit::Day, &["days", "day"]),
        (TimeUnit::Week, &["weeks", "week", "wks", "wk"]),
        (TimeUnit::Month, &["months", "month", "mos", "mo"]),
        (TimeUnit::Year, &["years", "year", "yrs", "yr"]),
    ],

    number_words: &[
        ("a", 1),
        ("an", 1),
        ("one", 1),
        ("two", 2),
        ("three", 3),
        ("four", 4),
        ("five", 5),
        ("six", 6),
        ("seven", 7),
        ("eight", 8),
        ("nine", 9),
        ("ten", 10),
        ("eleven", 11),
        ("twelve", 12),
        ("thirteen", 13),
        ("fourteen", 14),
        ("fifteen", 15),
        ("twenty", 20),
        ("thirty", 30),
        ("forty", 40),
        ("fifty", 50),
        ("hundred", 100),
    ],

    date_order: DateOrder::MDY,
};
