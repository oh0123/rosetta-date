use rosetta_date::*;

#[test]
fn test_hours_debug() {
    let base = RosettaDateTime::now_utc();

    // Call each parser independently
    let langs = rosetta_date::i18n::detect_language("hours ago");
    println!(
        "Detected langs: {:?}",
        langs.iter().map(|l| l.code).collect::<Vec<_>>()
    );

    for l in langs {
        println!("Trying {}", l.code);
        if let Some(dt) = rosetta_date::nlp::try_relative_parse("hours ago", &base, l) {
            println!("{} relative: {:?}", l.code, dt);
        }
        if let Some(dt) = rosetta_date::nlp::try_modifier_unit("hours ago", &base, l) {
            println!("{} modifier: {:?}", l.code, dt);
        }
        if let Some(dt) = rosetta_date::nlp::try_absolute_nlp("hours ago", &base, l) {
            println!("{} absolute: {:?}", l.code, dt);
        }
    }
}
