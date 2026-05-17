use rosetta_date::parse;

fn main() {
    println!("### Basic Parsing Example ###\n");

    let dates = vec![
        "2021-05-01T01:17:02.604456Z",
        "Wed, 02 Jun 2021 06:31:39 GMT",
        "2019-11-29 08:08-08",
        "2014-04-26 05:24:37 PM",
        "1620021848429",
    ];

    for val in dates {
        match parse(val) {
            Ok(dt) => println!("Parsed {:<30} -> {:?}", val, dt),
            Err(e) => println!("Failed {:<30} -> {}", val, e),
        }
    }
}
