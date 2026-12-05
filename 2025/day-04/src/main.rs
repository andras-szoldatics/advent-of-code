use std::{collections::HashSet, fs::read_to_string};

const EASY_ACCESS: usize = 4;

#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
struct Roll {
    row: i64,
    column: i64,
}

fn parse_line(line: (usize, &str)) -> Vec<Roll> {
    let row = i64::try_from(line.0).expect("row index does not fit");
    let mut rolls = Vec::new();

    for (ix, c) in line.1.chars().enumerate() {
        let column = i64::try_from(ix).expect("column index does not fit");

        if c == '@' {
            let roll = Roll {
                row,
                column,
            };
            rolls.push(roll);
        }
    }

    rolls
}

fn parse_from_file() -> HashSet<Roll> {
    read_to_string("input.txt")
        .unwrap()
        .lines()
        .enumerate()
        .flat_map(parse_line)
        .collect::<HashSet<_>>()
}

fn find_easy_rolls(rolls: &HashSet<Roll>) -> HashSet<Roll> {
    let mut easy_rolls = HashSet::new();

    for roll in rolls {
        // temporary storage
        let mut cursor = *roll;
        let mut count = 0;

        // check 8 adjecency
        for row_delta in -1..=1 {
            // move the cursor
            cursor.row = roll.row + row_delta;

            for column_delta in -1..=1 {
                // move the cursor
                cursor.column = roll.column + column_delta;

                // skip same field
                if cursor == *roll {
                    continue;
                }

                // check for ease of access
                if rolls.contains(&cursor) {
                    count += 1;
                }
            }
        }

        if count < EASY_ACCESS {
            easy_rolls.insert(*roll);
        }
    }

    easy_rolls
}

fn remove_easy_rolls(rolls: HashSet<Roll>) -> usize {
    let mut remaining_rolls = rolls;

    // setup for iteration
    let mut easy_rolls = find_easy_rolls(&remaining_rolls);
    let mut removed = 0;

    while !easy_rolls.is_empty() {
        // remove easy rolls from the input
        for roll in &easy_rolls {
            remaining_rolls.remove(roll);
        }

        // count removed rolls
        removed += easy_rolls.len();

        // re-generate easy rolls
        easy_rolls = find_easy_rolls(&remaining_rolls);
    }

    removed
}

fn main() {
    // parse input file
    let rolls = parse_from_file();

    // first part
    let easy_rolls = find_easy_rolls(&rolls);
    println!("count of easily accessible rolls: {}", easy_rolls.len());

    // second part
    let second_count = remove_easy_rolls(rolls);
    println!("count of removed rolls: {second_count}");
}
