//! Multi-language integration tests — inspired by Python dateparser examples.
#![allow(unused)]
use rosetta_date::*;

fn base() -> RosettaDateTime {
    // 2019-09-08 12:46:00 UTC  (matches the dateparser examples)
    RosettaDateTime::from_components(2019, 9, 8, 12, 46, 0, TzOffset::UTC).unwrap()
}

// ────────────────────────────────────────────────────────────────────────
// Spanish
// ────────────────────────────────────────────────────────────────────────
#[cfg(feature = "lang-es")]
mod spanish {
    use super::*;

    #[test]
    fn absolute_full_date() {
        // "Martes 21 de Octubre de 2014" → 2014-10-21
        let dt = parse("Martes 21 de Octubre de 2014").unwrap();
        assert_eq!(dt.year(), 2014);
        assert_eq!(dt.month(), 10);
        assert_eq!(dt.day(), 21);
    }

    #[test]
    fn relative_hace_horas() {
        // "hace 2 horas" → 2 hours ago
        let opts = ParseOptions {
            base_time: Some(base()),
            ..Default::default()
        };
        let dt = parse_with_options("hace 2 horas", &opts).unwrap();
        assert_eq!(dt.hour(), 10);
        assert_eq!(dt.minute(), 46);
    }

    #[test]
    fn special_ayer() {
        let opts = ParseOptions {
            base_time: Some(base()),
            ..Default::default()
        };
        let dt = parse_with_options("ayer", &opts).unwrap();
        assert_eq!(dt.day(), 7);
    }

    #[test]
    fn relative_hace_3_dias() {
        let opts = ParseOptions {
            base_time: Some(base()),
            ..Default::default()
        };
        let dt = parse_with_options("hace 3 días", &opts).unwrap();
        assert_eq!(dt.day(), 5);
    }
}

// ────────────────────────────────────────────────────────────────────────
// French
// ────────────────────────────────────────────────────────────────────────
#[cfg(feature = "lang-fr")]
mod french {
    use super::*;

    #[test]
    fn absolute_with_time() {
        // "Le 11 Décembre 2014 à 09:00" → 2014-12-11 09:00
        let dt = parse("Le 11 Décembre 2014 à 09:00").unwrap();
        assert_eq!(dt.year(), 2014);
        assert_eq!(dt.month(), 12);
        assert_eq!(dt.day(), 11);
        assert_eq!(dt.hour(), 9);
        assert_eq!(dt.minute(), 0);
    }

    #[test]
    fn relative_il_y_a() {
        // "il y a 3 heures" → 3 hours ago
        let opts = ParseOptions {
            base_time: Some(base()),
            ..Default::default()
        };
        let dt = parse_with_options("il y a 3 heures", &opts).unwrap();
        assert_eq!(dt.hour(), 9);
    }

    #[test]
    fn special_hier() {
        let opts = ParseOptions {
            base_time: Some(base()),
            ..Default::default()
        };
        let dt = parse_with_options("hier", &opts).unwrap();
        assert_eq!(dt.day(), 7);
    }
}

// ────────────────────────────────────────────────────────────────────────
// Russian
// ────────────────────────────────────────────────────────────────────────
#[cfg(feature = "lang-ru")]
mod russian {
    use super::*;

    #[test]
    fn absolute_with_time() {
        // "13 января 2015 г. в 13:34" → 2015-01-13 13:34
        let dt = parse("13 января 2015 г. в 13:34").unwrap();
        assert_eq!(dt.year(), 2015);
        assert_eq!(dt.month(), 1);
        assert_eq!(dt.day(), 13);
        assert_eq!(dt.hour(), 13);
        assert_eq!(dt.minute(), 34);
    }

    #[test]
    fn relative_nazad() {
        // "5 часов назад" → 5 hours ago
        let opts = ParseOptions {
            base_time: Some(base()),
            ..Default::default()
        };
        let dt = parse_with_options("5 часов назад", &opts).unwrap();
        assert_eq!(dt.hour(), 7);
    }

    #[test]
    fn special_vchera() {
        let opts = ParseOptions {
            base_time: Some(base()),
            ..Default::default()
        };
        let dt = parse_with_options("вчера", &opts).unwrap();
        assert_eq!(dt.day(), 7);
    }
}

// ────────────────────────────────────────────────────────────────────────
// Turkish
// ────────────────────────────────────────────────────────────────────────
#[cfg(feature = "lang-tr")]
mod turkish {
    use super::*;

    #[test]
    fn relative_with_approx() {
        // "yaklaşık 23 saat önce" → ~23 hours ago
        let opts = ParseOptions {
            base_time: Some(base()),
            ..Default::default()
        };
        let dt = parse_with_options("yaklaşık 23 saat önce", &opts).unwrap();
        // 12:46 - 23h = 13:46 previous day
        assert_eq!(dt.day(), 7);
        assert_eq!(dt.hour(), 13);
        assert_eq!(dt.minute(), 46);
    }

    #[test]
    fn special_dun() {
        let opts = ParseOptions {
            base_time: Some(base()),
            ..Default::default()
        };
        let dt = parse_with_options("dün", &opts).unwrap();
        assert_eq!(dt.day(), 7);
    }

    #[test]
    fn absolute_turkish_date() {
        let dt = parse("21 Ekim 2014").unwrap();
        assert_eq!(dt.year(), 2014);
        assert_eq!(dt.month(), 10);
        assert_eq!(dt.day(), 21);
    }
}

// ────────────────────────────────────────────────────────────────────────
// Thai
// ────────────────────────────────────────────────────────────────────────
#[cfg(feature = "lang-th")]
mod thai {
    use super::*;

    #[test]
    fn absolute_with_am() {
        // "1 ตุลาคม 2005, 1:00 AM" → 2005-10-01 01:00
        let dt = parse("1 ตุลาคม 2005, 1:00 AM").unwrap();
        assert_eq!(dt.year(), 2005);
        assert_eq!(dt.month(), 10);
        assert_eq!(dt.day(), 1);
        assert_eq!(dt.hour(), 1);
        assert_eq!(dt.minute(), 0);
    }

    #[test]
    fn relative_thai() {
        let opts = ParseOptions {
            base_time: Some(base()),
            ..Default::default()
        };
        let dt = parse_with_options("2 ชั่วโมงที่แล้ว", &opts).unwrap();
        assert_eq!(dt.hour(), 10);
    }
}

// ────────────────────────────────────────────────────────────────────────
// German
// ────────────────────────────────────────────────────────────────────────
#[cfg(feature = "lang-de")]
mod german {
    use super::*;

    #[test]
    fn relative_vor() {
        // "vor 2 Stunden" → 2 hours ago
        let opts = ParseOptions {
            base_time: Some(base()),
            ..Default::default()
        };
        let dt = parse_with_options("vor 2 Stunden", &opts).unwrap();
        assert_eq!(dt.hour(), 10);
    }

    #[test]
    fn absolute_german_date() {
        let dt = parse("21 Oktober 2014").unwrap();
        assert_eq!(dt.year(), 2014);
        assert_eq!(dt.month(), 10);
        assert_eq!(dt.day(), 21);
    }

    #[test]
    fn special_gestern() {
        let opts = ParseOptions {
            base_time: Some(base()),
            ..Default::default()
        };
        let dt = parse_with_options("gestern", &opts).unwrap();
        assert_eq!(dt.day(), 7);
    }
}

// ────────────────────────────────────────────────────────────────────────
// Italian
// ────────────────────────────────────────────────────────────────────────
#[cfg(feature = "lang-it")]
mod italian {
    use super::*;

    #[test]
    fn relative_ore_fa() {
        // "2 ore fa" → 2 hours ago
        let opts = ParseOptions {
            base_time: Some(base()),
            ..Default::default()
        };
        let dt = parse_with_options("2 ore fa", &opts).unwrap();
        assert_eq!(dt.hour(), 10);
    }

    #[test]
    fn absolute_italian_date() {
        let dt = parse("21 Ottobre 2014").unwrap();
        assert_eq!(dt.year(), 2014);
        assert_eq!(dt.month(), 10);
        assert_eq!(dt.day(), 21);
    }

    #[test]
    fn special_ieri() {
        let opts = ParseOptions {
            base_time: Some(base()),
            ..Default::default()
        };
        let dt = parse_with_options("ieri", &opts).unwrap();
        assert_eq!(dt.day(), 7);
    }
}

// ────────────────────────────────────────────────────────────────────────
// Japanese
// ────────────────────────────────────────────────────────────────────────
#[cfg(feature = "lang-ja")]
mod japanese {
    use super::*;

    #[test]
    fn relative_hours_ago() {
        // "2時間前" → 2 hours ago
        let opts = ParseOptions {
            base_time: Some(base()),
            ..Default::default()
        };
        let dt = parse_with_options("2時間前", &opts).unwrap();
        assert_eq!(dt.hour(), 10);
    }

    #[test]
    fn special_kinou() {
        let opts = ParseOptions {
            base_time: Some(base()),
            ..Default::default()
        };
        let dt = parse_with_options("昨日", &opts).unwrap();
        assert_eq!(dt.day(), 7);
    }
}

// ────────────────────────────────────────────────────────────────────────
// Portuguese
// ────────────────────────────────────────────────────────────────────────
#[cfg(feature = "lang-pt")]
mod portuguese {
    use super::*;

    #[test]
    fn relative_ha_prefix() {
        // "há 3 horas" → 3 hours ago
        let opts = ParseOptions {
            base_time: Some(base()),
            ..Default::default()
        };
        let dt = parse_with_options("há 3 horas", &opts).unwrap();
        assert_eq!(dt.hour(), 9);
    }

    #[test]
    fn absolute_portuguese_date() {
        let dt = parse("21 de Outubro de 2014").unwrap();
        assert_eq!(dt.year(), 2014);
        assert_eq!(dt.month(), 10);
        assert_eq!(dt.day(), 21);
    }

    #[test]
    fn special_ontem() {
        let opts = ParseOptions {
            base_time: Some(base()),
            ..Default::default()
        };
        let dt = parse_with_options("ontem", &opts).unwrap();
        assert_eq!(dt.day(), 7);
    }
}

// ────────────────────────────────────────────────────────────────────────
// Korean
// ────────────────────────────────────────────────────────────────────────
#[cfg(feature = "lang-ko")]
mod korean {
    use super::*;

    #[test]
    fn relative_hours_ago() {
        // "2시간 전" → 2 hours ago
        let opts = ParseOptions {
            base_time: Some(base()),
            ..Default::default()
        };
        let dt = parse_with_options("2시간 전", &opts).unwrap();
        assert_eq!(dt.hour(), 10);
    }

    #[test]
    fn special_eoje() {
        let opts = ParseOptions {
            base_time: Some(base()),
            ..Default::default()
        };
        let dt = parse_with_options("어제", &opts).unwrap();
        assert_eq!(dt.day(), 7);
    }
}

// ────────────────────────────────────────────────────────────────────────
// Chinese (existing, with dateparser-style test)
// ────────────────────────────────────────────────────────────────────────
#[cfg(feature = "lang-zh")]
mod chinese {
    use super::*;

    #[test]
    fn relative_2_hours_ago() {
        // "2小时前" → 2 hours ago
        let base_dt =
            RosettaDateTime::from_components(2018, 5, 31, 22, 30, 0, TzOffset::UTC).unwrap();
        let opts = ParseOptions {
            base_time: Some(base_dt),
            ..Default::default()
        };
        let dt = parse_with_options("2小时前", &opts).unwrap();
        assert_eq!(dt.hour(), 20);
        assert_eq!(dt.minute(), 30);
    }
}
