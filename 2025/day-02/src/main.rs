use std::{
    collections::{HashMap, HashSet},
    fs::read_to_string,
};

#[derive(Debug)]
struct Range {
    // limits of the range
    pub minimum: i64,
    pub maximum: i64,
    // helper values
    pub start_numbers: HashMap<usize, i64>,
}

impl TryFrom<&str> for Range {
    type Error = &'static str;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let (f, t) = value.split_once('-').ok_or("invalid range")?;

        let minimum = f.parse().map_err(|_| "invalid minimum")?;
        let maximum = t.parse().map_err(|_| "invalid maximum")?;

        let mut start_numbers = HashMap::new();
        for ix in 2..=t.len() {
            let cutoff = f.len() / ix;
            let number = f[..cutoff].parse().unwrap_or(1);
            start_numbers.insert(ix, number);
        }

        Ok(Self {
            minimum,
            maximum,
            start_numbers,
        })
    }
}

fn parse_from_file() -> Vec<Range> {
    read_to_string("input.txt")
        .unwrap()
        .split(',')
        .map(str::trim)
        .map(Range::try_from)
        .filter_map(Result::ok)
        .collect::<Vec<_>>()
}

fn invalid_ids(range: &Range) -> (i64, i64) {
    let mut invalids = HashSet::new();
    let mut first_sum = 0;

    for (&ix, &n) in range.start_numbers.iter() {
        let mut number = n;
        let mut cursor = n.to_string().repeat(ix).parse::<i64>().unwrap();

        while cursor <= range.maximum {
            if cursor >= range.minimum {
                // collect candidates, when necessary
                invalids.insert(cursor);

                if ix == 2 {
                    first_sum += cursor;
                }
            }

            // generate next candidate
            number += 1;
            cursor = number.to_string().repeat(ix).parse::<i64>().unwrap();
        }
    }

    (first_sum, invalids.into_iter().sum())
}

fn main() {
    // parse input file
    let ranges = parse_from_file();

    // first & second part
    let mut first_sum = 0;
    let mut second_sum = 0;

    for range in &ranges {
        let (range_first_sum, range_second_sum) = invalid_ids(range);

        first_sum += range_first_sum;
        second_sum += range_second_sum;
    }

    println!("first sum of invalid IDs: {first_sum}");
    println!("second sum of invalid IDs: {second_sum}");
}
