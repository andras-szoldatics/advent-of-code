use std::fs::read_to_string;

type Banks = Vec<i64>;

fn banks_from(value: &str) -> Banks {
    value
        .chars()
        .map(|c| i64::from(c.to_digit(10).unwrap_or_default()))
        .collect::<Vec<_>>()
}

fn parse_from_file() -> Vec<Banks> {
    read_to_string("input.txt")
        .unwrap()
        .lines()
        .map(banks_from)
        .collect::<Vec<_>>()
}

fn best_joltage(banks: &[i64]) -> (i64, usize) {
    // find the best value in the first "half"
    let mut best = i64::MIN;
    let mut best_ix = 0;

    for (ix, &value) in banks.iter().enumerate() {
        if best < value {
            best = value;
            best_ix = ix;
        }
    }

    (best, best_ix)
}

fn largest_joltage(banks: &[i64], count: usize) -> i64 {
    let mut current_joltage = 0;

    // setup for iteration
    let mut scan_from = 0;

    // execute N scans of the batteries
    for scan_to in (banks.len() - count..).take(count) {
        // setup input slice
        let input = &banks[scan_from..=scan_to];
        let (best, best_ix) = best_joltage(input);

        // increment joltage
        current_joltage *= 10;
        current_joltage += best;

        // shift scan parameters
        scan_from = scan_from + best_ix + 1;
    }

    current_joltage
}

fn main() {
    // parse input file
    let banks = parse_from_file();

    // first part
    let mut first_total = 0;
    for bank in &banks {
        first_total += largest_joltage(bank, 2);
    }
    println!("first total output joltage: {first_total}");

    // second part
    let mut second_total = 0;
    for bank in &banks {
        second_total += largest_joltage(bank, 12);
    }
    println!("second total output joltage: {second_total}");
}
