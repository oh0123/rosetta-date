//! Chinese (中文) language data for date parsing and formatting.

use super::*;

pub static CHINESE: LanguageData = LanguageData {
    code: "zh",
    name: "中文",

    months_long: &[
        "一月",
        "二月",
        "三月",
        "四月",
        "五月",
        "六月",
        "七月",
        "八月",
        "九月",
        "十月",
        "十一月",
        "十二月",
    ],
    months_short: &[
        "1月", "2月", "3月", "4月", "5月", "6月", "7月", "8月", "9月", "10月", "11月", "12月",
    ],

    weekdays_long: &[
        "星期一",
        "星期二",
        "星期三",
        "星期四",
        "星期五",
        "星期六",
        "星期日",
    ],
    weekdays_short: &["周一", "周二", "周三", "周四", "周五", "周六", "周日"],

    am_indicators: &["上午", "早上", "凌晨", "am"],
    pm_indicators: &["下午", "晚上", "傍晚", "pm"],

    ago_words: &["前", "以前", "之前"],
    future_words: &["后", "以后", "之后"],
    future_prefix: &[],
    past_prefix: &[],

    special_words: &[
        (SpecialWord::Now, &["现在", "此刻", "刚刚"]),
        (SpecialWord::Yesterday, &["昨天", "昨日"]),
        (SpecialWord::Today, &["今天", "今日"]),
        (SpecialWord::Tomorrow, &["明天", "明日"]),
        (SpecialWord::DayBeforeYesterday, &["前天", "前日"]),
        (SpecialWord::DayAfterTomorrow, &["后天", "後天"]),
    ],

    last_words: &["上", "上个", "上一个", "去"],
    next_words: &["下", "下个", "下一个"],
    this_words: &["这", "这个", "本"],

    time_units: &[
        (TimeUnit::Second, &["秒钟", "秒"]),
        (TimeUnit::Minute, &["分钟", "分"]),
        (TimeUnit::Hour, &["个小时", "小时", "钟头"]),
        (TimeUnit::Day, &["天"]),
        (TimeUnit::Week, &["个星期", "星期", "礼拜", "周"]),
        (TimeUnit::Month, &["个月"]),
        (TimeUnit::Year, &["年"]),
    ],

    number_words: &[
        ("零", 0),
        ("〇", 0),
        ("一", 1),
        ("壹", 1),
        ("两", 2),
        ("二", 2),
        ("贰", 2),
        ("三", 3),
        ("叁", 3),
        ("四", 4),
        ("肆", 4),
        ("五", 5),
        ("伍", 5),
        ("六", 6),
        ("陆", 6),
        ("七", 7),
        ("柒", 7),
        ("八", 8),
        ("捌", 8),
        ("九", 9),
        ("玖", 9),
        ("十", 10),
        ("拾", 10),
        ("百", 100),
        ("佰", 100),
        ("千", 1000),
        ("仟", 1000),
        ("万", 10000),
        ("半", -1), // special: "半小时" = half hour = 30 min
    ],

    date_order: DateOrder::YMD,
};
