use rosetta_date::parse;

fn main() {
    println!("### Multi-language Date Parsing Example ###\n");

    let dates = vec![
        ("Italian", "29 agosto 2023"),
        ("Spanish / Galician", "29 de agosto de 2023"),
        ("German", "29. August 2023"),
        ("German", "30. Oktober 2024"),
        ("French", "29 août 2023"),
        ("Japanese", "2023年8月26日"),
        ("English", "8 May 2023"),
    ];

    for (lang, val) in dates {
        match parse(val) {
            Ok(dt) => {
                println!(
                    "[{:<18}] Parsed {:<25} -> {}-{:02}-{:02}",
                    lang,
                    val,
                    dt.year(),
                    dt.month(),
                    dt.day()
                );
            }
            Err(e) => println!("[{:<18}] Failed {:<25} -> {}", lang, val, e),
        }
    }
}
