use rosetta_date::{RosettaDateTime, format_datetime, i18n, time_ago};

fn main() {
    println!("### I18n Formatting Example ###\n");

    let now = RosettaDateTime::now_utc();
    let past = now.clone().add_seconds(-3600 * 24 * 3); // 3 days ago

    // Example formatting
    let es_str = format_datetime(&now, "%A, %d de %B de %Y", Some(&i18n::es::SPANISH));
    println!("Spanish Format: {}", es_str);

    let fr_str = format_datetime(&now, "%A, %d %B %Y", Some(&i18n::fr::FRENCH));
    println!("French Format:  {}", fr_str);

    // Relative time
    println!("\nRelative Time:");
    println!(
        "English:    {}",
        time_ago(&past, &now, Some(&i18n::en::ENGLISH))
    );
}
