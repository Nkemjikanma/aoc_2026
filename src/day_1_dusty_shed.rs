use std::collections::HashMap;
pub fn run() {
    // Get input
    let input = std::fs::read_to_string("inputs/day_1_rusty_shed.txt").expect("missing input");

    // Create hashmap for number:freq
    let mut number_stats = HashMap::new();

    // Create list from string input and update values into hashmap
    input.split("\n").for_each(|n| {
        let num_count = number_stats.entry(n.to_string()).or_insert(1);
        *num_count += 1;
    });

    // Create a list of (String, Freq) tuple so we can sort by freq
    let mut hash_tuple_vector: Vec<_> = number_stats.into_iter().collect();

    // Sort tuple by frequency
    hash_tuple_vector.sort_unstable_by_key(|map| map.1);

    // Filter out empty Keys
    let input_hash_tuple: Vec<_> = hash_tuple_vector
        .into_iter()
        .filter(|m| !m.0.is_empty())
        .collect();

    println!("Part 1: {:?}", part1(&input_hash_tuple));
    println!("Part 2: {:?}", part2(&input_hash_tuple));
}

fn part1(input: &[(String, i32)]) -> u64 {
    // get last 3 values
    let top3_values = input[input.len() - 3..].to_vec();

    let mut prod = 1;
    for item in top3_values {
        let num = item.0.parse::<u64>().unwrap();
        prod *= num;
    }

    prod
}

fn part2(input: &[(String, i32)]) -> u64 {
    // get first 3 values
    let bottom3_values = input[..3].to_vec();

    println!("{:?}", bottom3_values);

    let mut prod = 1;
    for item in bottom3_values {
        let num = item.0.parse::<u64>().unwrap();
        prod *= num;
    }

    prod
}
