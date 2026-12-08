use std::collections::HashMap;

fn parse_from_file() -> Vec<i64> {
    let input = std::fs::read_to_string("input.txt").unwrap();
    input
        .lines()
        .filter_map(|l| l.parse().ok())
        .collect::<Vec<_>>()
}

fn find_three_outliers(ids: &[i64]) -> (Vec<i64>, Vec<i64>) {
    let mut tally: HashMap<i64, i64> = HashMap::new();
    for &id in ids {
        *tally.entry(id).or_default() += 1;
    }

    let mut counts: Vec<_> = tally.into_iter().collect();
    counts.sort_by_key(|(_, count)| -count);

    // retrieve the first and the last three
    let first_batch = counts[0..3].iter().map(|(id, _)| *id).collect::<Vec<_>>();
    let last_batch = counts[counts.len() - 3..]
        .iter()
        .map(|(id, _)| *id)
        .collect::<Vec<_>>();

    (first_batch, last_batch)
}

fn main() {
    // parse from input file
    let ids = parse_from_file();

    // first & second part
    let (most_common, least_common) = find_three_outliers(&ids);
    let first_result = most_common.into_iter().product::<i64>();
    println!("multiplied most common IDs: {first_result}");

    let second_result = least_common.into_iter().product::<i64>();
    println!("multiplied least common IDs: {second_result}");
}
