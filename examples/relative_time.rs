use rosetta_date::{ParseOptions, parse_with_options};

fn main() {
    println!("### NLP & Relative Time Example ###\n");

    let now = rosetta_date::RosettaDateTime::now_utc();
    println!("Current Time: {:?}\n", now);

    let opts = ParseOptions {
        base_time: Some(now.clone()),
        ..Default::default()
    };

    let dates = vec!["2 hours ago", "in 3 days", "last monday"];

    for val in dates {
        match parse_with_options(val, &opts) {
            Ok(dt) => {
                let diff = dt.timestamp() - now.timestamp();
                println!("Parsed {:<15} -> {:?} (delta: {}s)", val, dt, diff);
            }
            Err(e) => println!("Failed {:<15} -> {}", val, e),
        }
    }
}
