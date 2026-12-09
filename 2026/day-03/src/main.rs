use std::collections::HashSet;

#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
struct Position {
    r: i64,
    c: i64,
}

type Forest = HashSet<Position>;

fn parse_from_file() -> Forest {
    let input = std::fs::read_to_string("input.txt").unwrap();
    let mut forest = Forest::new();

    for (row, line) in input.lines().enumerate() {
        let r = i64::try_from(row).unwrap();

        for (column, char) in line.chars().enumerate() {
            let c = i64::try_from(column).unwrap();

            if char == '#' {
                let position = Position { r, c };
                forest.insert(position);
            }
        }
    }

    forest
}

fn count_squares(forest: &Forest, straight_mode: bool) -> usize {
    let mut squares = 0;

    for first_corner in forest {
        for second_corner in forest {
            // filter pairs in a line or in a quadrant
            if first_corner.r > second_corner.r
                || first_corner.c >= second_corner.c
                || (straight_mode && first_corner.r != second_corner.r)
            {
                continue;
            }

            let delta = (
                second_corner.r - first_corner.r,
                second_corner.c - first_corner.c,
            );

            // calculate the third corner and check it
            let third_corner = Position {
                r: second_corner.r + delta.1,
                c: second_corner.c - delta.0,
            };
            if !forest.contains(&third_corner) {
                continue;
            }

            // calculate the fourth corner and check it
            let fourth_corner = Position {
                r: third_corner.r - delta.0,
                c: third_corner.c - delta.1,
            };
            if !forest.contains(&fourth_corner) {
                continue;
            }

            squares += 1;
        }
    }

    squares
}

fn main() {
    // parse from input file
    let forest = parse_from_file();

    // first part
    let first_count = count_squares(&forest, true);
    println!("# of squares in the forest: {first_count}");

    // second part
    let second_count = count_squares(&forest, false);
    println!("# of squares in the forest, for reals: {second_count}");
}
