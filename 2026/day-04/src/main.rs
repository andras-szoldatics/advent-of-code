use std::collections::HashSet;

fn wrap_barcode(barcode: &str, length: usize) -> bool {
    // setup for iteration
    let mut seen = vec![None; length];

    for (ix, present) in barcode.chars().enumerate() {
        if present == '?' {
            continue;
        }

        if let Some(past) = seen[ix % length] {
            if past != present {
                return false;
            }
        } else {
            seen[ix % length] = Some(present);
        }
    }

    true
}

fn solve_barcode(barcode: &str) -> usize {
    // collect the unique, non-? characters as a starting length
    let defined = barcode
        .chars()
        .filter(|c| *c != '?')
        .collect::<HashSet<_>>();
    let mut length = defined.len().max(1);

    while length < barcode.len() {
        if wrap_barcode(barcode, length) {
            return length;
        }

        length += 1;
    }

    // fallback to full length is handled already
    length
}

fn solve_barcodes(barcodes: &[String]) -> usize {
    barcodes.iter().map(|s| solve_barcode(s)).sum()
}

fn parse_from_file() -> Vec<String> {
    std::fs::read_to_string("input.txt")
        .unwrap()
        .lines()
        .map(str::to_string)
        .collect::<Vec<_>>()
}

fn main() {
    // parse from input file
    let barcodes = parse_from_file();

    // first part
    let first_total = solve_barcodes(&barcodes);
    println!("total number of required instructions: {first_total}");

    // second part
    let long_barcode = barcodes.concat();
    let second_total = solve_barcode(&long_barcode);
    println!("total number of required instructions for long barcode: {second_total}");
}
