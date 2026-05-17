//! Internationalization module: language data structures and registry.
//!
//! Language data is compiled into the binary for maximum performance.
//! Each language is gated behind a feature flag (e.g. `lang-en`, `lang-zh`).

#[cfg(feature = "lang-de")]
pub mod de;
#[cfg(feature = "lang-en")]
pub mod en;
#[cfg(feature = "lang-es")]
pub mod es;
#[cfg(feature = "lang-fr")]
pub mod fr;
#[cfg(feature = "lang-it")]
pub mod it;
#[cfg(feature = "lang-ja")]
pub mod ja;
#[cfg(feature = "lang-ko")]
pub mod ko;
#[cfg(feature = "lang-pt")]
pub mod pt;
#[cfg(feature = "lang-ru")]
pub mod ru;
#[cfg(feature = "lang-th")]
pub mod th;
#[cfg(feature = "lang-tr")]
pub mod tr;
#[cfg(feature = "lang-zh")]
pub mod zh;

/// Represents a time unit for relative time expressions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeUnit {
    Second,
    Minute,
    Hour,
    Day,
    Week,
    Month,
    Year,
}

/// Direction of a relative time expression.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// Indicates past ("ago", "前")
    Past,
    /// Indicates future ("from now", "后", "in")
    Future,
}

/// Special standalone time words that map to a fixed offset from "now".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpecialWord {
    Now,
    Yesterday,
    Today,
    Tomorrow,
    DayBeforeYesterday,
    DayAfterTomorrow,
}

/// Preferred date component order for a language/locale.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DateOrder {
    /// Year-Month-Day (ISO, Chinese, Japanese, Korean)
    YMD,
    /// Month-Day-Year (US English)
    MDY,
    /// Day-Month-Year (European, most of world)
    DMY,
}

/// Language-specific data for parsing and formatting dates.
///
/// All string data is `&'static` and compiled directly into the binary.
#[derive(Debug)]
pub struct LanguageData {
    /// ISO 639-1 language code (e.g. "en", "zh")
    pub code: &'static str,
    /// Human-readable language name
    pub name: &'static str,

    // -- Month names (index 0 = January) --
    pub months_long: &'static [&'static str; 12],
    pub months_short: &'static [&'static str; 12],

    // -- Weekday names (index 0 = Monday) --
    pub weekdays_long: &'static [&'static str; 7],
    pub weekdays_short: &'static [&'static str; 7],

    // -- AM / PM indicators --
    pub am_indicators: &'static [&'static str],
    pub pm_indicators: &'static [&'static str],

    // -- Relative time direction words --
    /// Words that appear *after* `<n> <unit>` to indicate the past (e.g. "ago")
    pub ago_words: &'static [&'static str],
    /// Words that appear *after* `<n> <unit>` to indicate the future (e.g. "from now", "later")
    pub future_words: &'static [&'static str],
    /// Prefixes that appear *before* `<n> <unit>` to indicate the future (e.g. "in")
    pub future_prefix: &'static [&'static str],
    /// Prefixes that appear *before* `<n> <unit>` to indicate the past
    /// (e.g. "hace" in Spanish, "il y a" in French, "vor" in German)
    pub past_prefix: &'static [&'static str],

    // -- Special standalone words --
    pub special_words: &'static [(SpecialWord, &'static [&'static str])],

    // -- Relative modifiers --
    pub last_words: &'static [&'static str],
    pub next_words: &'static [&'static str],
    pub this_words: &'static [&'static str],

    // -- Time unit keywords --
    pub time_units: &'static [(TimeUnit, &'static [&'static str])],

    // -- Number words (maps word → value) --
    pub number_words: &'static [(&'static str, i64)],

    // -- Default date component order --
    pub date_order: DateOrder,
}

/// Returns all available languages based on enabled feature flags.
#[allow(clippy::vec_init_then_push)]
pub fn available_languages() -> Vec<&'static LanguageData> {
    let mut langs = Vec::new();
    #[cfg(feature = "lang-en")]
    langs.push(&en::ENGLISH);
    #[cfg(feature = "lang-zh")]
    langs.push(&zh::CHINESE);
    #[cfg(feature = "lang-es")]
    langs.push(&es::SPANISH);
    #[cfg(feature = "lang-fr")]
    langs.push(&fr::FRENCH);
    #[cfg(feature = "lang-de")]
    langs.push(&de::GERMAN);
    #[cfg(feature = "lang-it")]
    langs.push(&it::ITALIAN);
    #[cfg(feature = "lang-ja")]
    langs.push(&ja::JAPANESE);
    #[cfg(feature = "lang-ru")]
    langs.push(&ru::RUSSIAN);
    #[cfg(feature = "lang-tr")]
    langs.push(&tr::TURKISH);
    #[cfg(feature = "lang-th")]
    langs.push(&th::THAI);
    #[cfg(feature = "lang-pt")]
    langs.push(&pt::PORTUGUESE);
    #[cfg(feature = "lang-ko")]
    langs.push(&ko::KOREAN);
    langs
}

/// Attempt to detect the language of a date string by scoring keyword matches.
pub fn detect_language(input_lower: &str) -> Vec<&'static LanguageData> {
    let langs = available_languages();

    let mut scored_langs = Vec::new();

    for lang in &langs {
        let mut score = 0usize;

        // Score month name matches
        for name in lang.months_long.iter().chain(lang.months_short.iter()) {
            if !name.is_empty() && input_lower.contains(*name) {
                score += 3;
            }
        }

        // Score weekday name matches
        for name in lang.weekdays_long.iter().chain(lang.weekdays_short.iter()) {
            if !name.is_empty() && input_lower.contains(*name) {
                score += 2;
            }
        }

        // Score relative/special keyword matches
        for word in lang
            .ago_words
            .iter()
            .chain(lang.future_words.iter())
            .chain(lang.future_prefix.iter())
            .chain(lang.past_prefix.iter())
            .chain(lang.last_words.iter())
            .chain(lang.next_words.iter())
        {
            if !word.is_empty() && input_lower.contains(*word) {
                score += 2;
            }
        }

        for &(_, words) in lang.special_words {
            for word in words {
                if !word.is_empty() && input_lower.contains(*word) {
                    score += 3;
                }
            }
        }

        // Score time unit keyword matches
        for &(_, keywords) in lang.time_units {
            for kw in keywords {
                if !kw.is_empty() && input_lower.contains(*kw) {
                    score += 1;
                }
            }
        }

        if score > 0 {
            scored_langs.push((*lang, score));
        }
    }

    scored_langs.sort_by_key(|&(_, score)| std::cmp::Reverse(score));
    scored_langs.into_iter().map(|(l, _)| l).collect()
}
