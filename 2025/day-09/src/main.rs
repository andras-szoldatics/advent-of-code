use std::collections::{HashMap, HashSet};

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash, Debug)]
struct Position {
    r: i64,
    c: i64,
}

impl Position {
    fn get_area(&self, other: &Position) -> i64 {
        // integer coordinates / coverage, so same coordinate is still 1 area
        ((self.r - other.r).abs() + 1) * ((self.c - other.c).abs() + 1)
    }
}

fn parse_from_file() -> Vec<Position> {
    let input = std::fs::read_to_string("input.txt").unwrap();
    let mut corners = Vec::new();

    for line in input.lines() {
        let parts: Vec<&str> = line.split(',').collect();

        match parts.as_slice() {
            [r, c] => {
                let r = r.parse().unwrap();
                let c = c.parse().unwrap();

                let position = Position { r, c };
                corners.push(position);
            }
            _ => {}
        }
    }

    corners
}

fn find_largest_rectangle(corners: &[Position]) -> i64 {
    let mut largest_area = i64::MIN;

    for (ix, from) in corners.iter().enumerate() {
        for to in corners.iter().skip(ix) {
            let area = from.get_area(to);

            if largest_area < area {
                largest_area = area;
            }
        }
    }

    largest_area
}

fn generate_edges(corners: &[Position]) -> Vec<(Position, Position)> {
    corners
        .iter()
        .copied()
        .zip(corners.iter().copied().cycle().skip(1))
        .take(corners.len())
        .collect()
}

fn compress_coordinates(values: impl IntoIterator<Item = i64>) -> (Vec<i64>, HashMap<i64, usize>) {
    let mut values: Vec<_> = values.into_iter().collect();
    values.sort_unstable();
    values.dedup();

    let indices = values
        .iter()
        .copied()
        .enumerate()
        .map(|(index, value)| (value, index))
        .collect();

    (values, indices)
}

fn find_largest_rectangle_inside(corners: &[Position]) -> i64 {
    // generate helper values
    let edges = generate_edges(corners);
    let (row_values, row_indices) = compress_coordinates(corners.iter().map(|corner| corner.r));
    let (column_values, column_indices) =
        compress_coordinates(corners.iter().map(|corner| corner.c));

    // find the inside blocks, now with a cache
    let row_count = row_values.len() - 1;
    let column_count = column_values.len() - 1;
    let mut inside_blocks = HashSet::new();
    let mut prefix = vec![vec![0usize; column_count + 1]; row_count + 1];

    for row_ix in 0..row_count {
        // we start outside, duh
        let mut inside = false;

        for column_ix in 0..column_count {
            // if both corners are present, we switched
            let row_start = row_values[row_ix];
            let row_end = row_values[row_ix + 1];
            let column = column_values[column_ix];

            let crossings = edges
                .iter()
                .filter(|(a, b)| {
                    a.c == b.c
                        && a.c == column
                        && a.r.min(b.r) <= row_start
                        && a.r.max(b.r) >= row_end
                })
                .count();

            if crossings == 1 {
                inside = !inside;
            }

            if inside {
                // switched to inside, already inside
                inside_blocks.insert((row_ix, column_ix));
            }

            let cell = usize::from(inside);
            prefix[row_ix + 1][column_ix + 1] = cell - prefix[row_ix][column_ix]
                + prefix[row_ix][column_ix + 1]
                + prefix[row_ix + 1][column_ix];
        }
    }

    // every rectangle must have a pair of input corners as opposite corners.
    let mut largest_area = i64::MIN;

    for (ix, first) in corners.iter().enumerate() {
        for second in corners.iter().skip(ix + 1) {
            // filter by area first
            let area = first.get_area(second);
            if largest_area >= area {
                continue;
            }

            // move corner coordinates to a top left -> bottom right
            let row_left = first.r.min(second.r);
            let row_right = first.r.max(second.r);
            let column_top = first.c.min(second.c);
            let column_bottom = first.c.max(second.c);

            // generate block positions in a top left -> bottom right configuration
            let block_row_left = row_indices[&row_left];
            let block_row_right = row_indices[&row_right];
            let block_column_top = column_indices[&column_top];
            let block_column_bottom = column_indices[&column_bottom];

            // check valid blocks
            let inside_count = prefix[block_row_right][block_column_bottom]
                + prefix[block_row_left][block_column_top]
                - prefix[block_row_left][block_column_bottom]
                - prefix[block_row_right][block_column_top];

            if inside_count
                == (block_row_right - block_row_left) * (block_column_bottom - block_column_top)
            {
                // this is a valid area, as it has no holes
                largest_area = area;
            }
        }
    }

    largest_area
}

fn main() {
    // parse input file
    let corners = parse_from_file();

    // first part
    let largest_rectangle = find_largest_rectangle(&corners);
    println!("largest rectangle: {largest_rectangle}");

    // second part
    let largest_rectangle_inside = find_largest_rectangle_inside(&corners);
    println!("largest rectangle inside: {largest_rectangle_inside}");
}
