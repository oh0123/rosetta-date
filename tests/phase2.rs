use rosetta_date::parse;

fn check(input: &str, _expected_pattern: &str) {
    let dt = parse(input).unwrap_or_else(|_| panic!("Failed to parse: {}", input));
    // For now we just verify it parses without error.
    // Further assertions can be added to verify exact outputs.
    assert!(dt.year() > 1900 && dt.year() < 2100);
}

#[test]
fn test_unix_timestamp() {
    check("1511648546", "unix seconds");
    check("1620021848429", "unix ms");
    check("1620024872717915000", "unix ns");
}

#[test]
fn test_rfc3339_rfc2822() {
    check("2021-05-01T01:17:02.604456Z", "rfc3339");
    check("2017-11-25T22:34:50Z", "rfc3339");
    check("Wed, 02 Jun 2021 06:31:39 GMT", "rfc2822");
}

#[test]
fn test_postgres_timestamp() {
    check("2019-11-29 08:08-08", "postgres no sec");
    check("2019-11-29 08:08:05-08", "postgres sec");
    check("2021-05-02 23:31:36.0741-07", "postgres fractional");
    check("2019-11-29 08:15:47.624504-08", "postgres fractional");
    check("2017-07-19 03:21:51+00:00", "postgres full tz");
}

#[test]
fn test_yyyy_mm_dd_hh_mm_ss() {
    check("2014-04-26 05:24:37 PM", "am/pm");
    check("2021-04-30 21:14", "no sec");
    check("2021-04-30 21:14:10", "sec");
    check("2021-04-30 21:14:10.052282", "frac sec");
    check("2014-04-26 17:24:37.123", "frac sec");
    check("2012-08-03 18:31:59.257000000", "frac sec ns");
}

#[test]
fn test_yyyy_mm_dd_hh_mm_ss_z() {
    check("2017-11-25 13:31:15 PST", "tz");
    check("2017-11-25 13:31 PST", "no sec tz");
    check("2014-12-16 06:20:00 UTC", "UTC");
    check("2014-04-26 13:13:43 +0800", "offset");
    check("2014-04-26 13:13:44 +09:00", "offset colon");
    check("2015-09-30 18:48:56.35272715 UTC", "frac UTC");
}

#[test]
fn test_date_only_and_tz() {
    check("2021-02-21", "date only");
    check("2021-02-21 PST", "date tz");
    check("2020-07-20+08:00", "date offset");
}

#[test]
fn test_time_only() {
    check("01:06:06", "time only");
    check("4:00pm", "time ampm");
    check("6:00 AM", "time ampm space");
    check("01:06:06 PST", "time tz");
    check("4:00pm PST", "time ampm tz");
}

#[test]
fn test_month_name_formats() {
    check("May 6 at 9:24 PM", "Mon dd at hh:mm PM");
    check("May 27 02:45:27", "Mon dd hh:mm:ss");
    check("May 8, 2009 5:57:51 PM", "Mon dd, yyyy hh:mm:ss PM");
    check("September 17, 2012 10:09am", "Mon dd, yyyy hh:mm am");
    check("September 17, 2012, 10:10:09", "Mon dd, yyyy, hh:mm:ss");
    check("May 02, 2021 15:51:31 UTC", "Mon dd, yyyy hh:mm:ss tz");
    check("May 26, 2021, 12:49 AM PDT", "Mon dd, yyyy, hh:mm AM tz");
    check(
        "September 17, 2012 at 10:09am PST",
        "Mon dd, yyyy at hh:mm am tz",
    );
    check("2021-Feb-21", "yyyy-mon-dd");
    check("May 25, 2021", "Mon dd, yyyy");
    check("oct 7, 1970", "mon dd, yyyy");
    check("oct. 7, 1970", "mon. dd, yyyy");
    check("12 Feb 2006, 19:17", "dd Mon yyyy, hh:mm");
    check("14 May 2019 19:11:40.164", "dd Mon yyyy hh:mm:ss.frac");
    check("7 oct 70", "dd mon yy");
    check("03 February 2013", "dd Month yyyy");
}

#[test]
fn test_slash_and_dot_formats() {
    check("4/8/2014 22:05", "m/d/yyyy hh:mm");
    check("04/08/2014 22:05", "mm/dd/yyyy hh:mm");
    check("4/8/14 22:05", "m/d/yy hh:mm");
    check("8/8/1965 12:00:00 AM", "m/d/yyyy hh:mm:ss AM");
    check("8/8/1965 01:00 PM", "m/d/yyyy hh:mm PM");
    check("03/19/2012 10:11:59.3186369", "mm/dd/yyyy hh:mm:ss.frac");
    check("3/31/2014", "m/d/yyyy");
    check("8/1/71", "m/d/yy");
    check("2014/4/8 22:05", "yyyy/m/d hh:mm");
    check("2012/03/19 10:11:59.3186369", "yyyy/mm/dd hh:mm:ss.frac");
    check("2014/03/31", "yyyy/mm/dd");
    check("3.31.2014", "m.d.yyyy");
    check("08.21.71", "mm.dd.yy");
    check("2014.03.30", "yyyy.mm.dd");
    check("2014.03", "yyyy.mm");
}

#[test]
fn test_mysql_log() {
    check("171113 14:14:20", "yymmdd hh:mm:ss");
}

#[test]
fn test_chinese_formats() {
    check("2014年04月08日11时25分18秒", "chinese full");
    check("2014年04月08日", "chinese date");
}
