//! Turkish (Türkçe) language data.
use super::*;

pub static TURKISH: LanguageData = LanguageData {
    code: "tr",
    name: "Türkçe",
    months_long: &[
        "ocak", "şubat", "mart", "nisan", "mayıs", "haziran", "temmuz", "ağustos", "eylül", "ekim",
        "kasım", "aralık",
    ],
    months_short: &[
        "oca", "şub", "mar", "nis", "may", "haz", "tem", "ağu", "eyl", "eki", "kas", "ara",
    ],
    weekdays_long: &[
        "pazartesi",
        "salı",
        "çarşamba",
        "perşembe",
        "cuma",
        "cumartesi",
        "pazar",
    ],
    weekdays_short: &["pzt", "sal", "çar", "per", "cum", "cmt", "paz"],
    am_indicators: &["öğleden önce", "am"],
    pm_indicators: &["öğleden sonra", "pm"],
    ago_words: &["önce"],
    future_words: &["sonra"],
    future_prefix: &[],
    past_prefix: &[],
    special_words: &[
        (SpecialWord::Now, &["şimdi", "şu an"]),
        (SpecialWord::Yesterday, &["dün"]),
        (SpecialWord::Today, &["bugün"]),
        (SpecialWord::Tomorrow, &["yarın"]),
        (
            SpecialWord::DayBeforeYesterday,
            &["evvelsi gün", "önceki gün"],
        ),
        (SpecialWord::DayAfterTomorrow, &["öbür gün"]),
    ],
    last_words: &["geçen", "önceki"],
    next_words: &["gelecek", "sonraki", "önümüzdeki"],
    this_words: &["bu"],
    time_units: &[
        (TimeUnit::Second, &["saniye"]),
        (TimeUnit::Minute, &["dakika"]),
        (TimeUnit::Hour, &["saat"]),
        (TimeUnit::Day, &["gün"]),
        (TimeUnit::Week, &["hafta"]),
        (TimeUnit::Month, &["ay"]),
        (TimeUnit::Year, &["yıl"]),
    ],
    number_words: &[
        ("bir", 1),
        ("iki", 2),
        ("üç", 3),
        ("dört", 4),
        ("beş", 5),
        ("altı", 6),
        ("yedi", 7),
        ("sekiz", 8),
        ("dokuz", 9),
        ("on", 10),
        ("yaklaşık", 0), // "approximately" — noise word, maps to 0 so it's ignored
    ],
    date_order: DateOrder::DMY,
};
