use rosetta_date::*;
#[test]
fn test_hours() {
    let dt = parse("hours ago");
    println!("{:?}", dt);
}
