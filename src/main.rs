mod day_1_dusty_shed;

/**
* To run exercise - cargo run -- 1
* */
fn main() {
    let day: u32 = std::env::args()
        .nth(1)
        .and_then(|d| d.parse().ok())
        .unwrap_or(1);

    match day {
        1 => day_1_dusty_shed::run(),
        _ => println!("day {day} not done yet"),
    }
}
