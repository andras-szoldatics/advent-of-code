use std::fs::read_to_string;

type Range = (i64, i64);

#[derive(Debug)]
struct CafeteriaDB {
    ranges: Vec<Range>,
    available: Vec<i64>,
}

fn parse_range(line: &str) -> Option<(i64, i64)> {
    let (f, t) = line.split_once('-')?;

    let from = f.parse().ok()?;
    let to = t.parse().ok()?;
    Some((from, to))
}

fn parse_from_file() -> CafeteriaDB {
    let input = read_to_string("input.txt").unwrap();
    let (front, back) = input.split_once("\n\n").expect("no empty line in input");

    let mut ranges = front.lines().filter_map(parse_range).collect::<Vec<_>>();
    ranges.sort_unstable();

    let mut available = back
        .lines()
        .filter_map(|l| l.parse().ok())
        .collect::<Vec<_>>();
    available.sort_unstable();

    CafeteriaDB { ranges, available }
}

fn find_fresh_ingredients(db: &CafeteriaDB) -> usize {
    let mut count = 0;

    for ingredient in &db.available {
        for &(from, to) in &db.ranges {
            // check for a simple match
            if (from..=to).contains(ingredient) {
                count += 1;
                break;
            }

            // check if we are over the range
            if *ingredient < from {
                break;
            }
        }
    }

    count
}

fn collapse_all_ingredients(ranges: &[Range]) -> i64 {
    let mut processed_ranges: Vec<Range> = Vec::new();

    // check each range for insertion / merge
    for (from, to) in ranges {
        let mut merged = false;

        for processed in &mut processed_ranges {
            // ranges are already sorted on parsing
            if (processed.0..=processed.1).contains(from) {
                if processed.1 < *to {
                    processed.1 = *to;
                }

                // mark as merged
                merged = true;
                break;
            }
        }

        if !merged {
            processed_ranges.push((*from, *to));
        }
    }

    // calculate the total coverage
    let mut coverage = 0;

    for &processed in &processed_ranges {
        coverage += processed.1 - processed.0 + 1;
    }

    coverage
}

fn main() {
    // parse input file
    let db = parse_from_file();

    // first part
    let first_count = find_fresh_ingredients(&db);
    println!("# of fresh ingredients: {first_count}");

    // second part
    let second_count = collapse_all_ingredients(&db.ranges);
    println!("# of collapsed ingredients: {second_count}");
}
