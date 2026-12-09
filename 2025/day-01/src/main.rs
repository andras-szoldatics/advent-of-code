use std::fs::read_to_string;

const SIZE: i64 = 100;
const START: i64 = 50;
const MATCH: i64 = 0;

#[derive(Debug)]
enum Direction {
    Left,
    Right,
}

#[derive(Debug)]
struct Rotation {
    direction: Direction,
    amount: i64,
}

impl TryFrom<&str> for Rotation {
    type Error = &'static str;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let (tmp, amount) = value.split_at(1);
        let direction = match tmp {
            "L" => Direction::Left,
            "R" => Direction::Right,
            _ => return Err("invalid direction"),
        };

        let amount = amount.parse().map_err(|_| "invalid number")?;

        let rotation = Self { direction, amount };
        Ok(rotation)
    }
}

fn parse_from_file() -> Vec<Rotation> {
    read_to_string("input.txt")
        .unwrap()
        .lines()
        .map(str::trim)
        .map(Rotation::try_from)
        .filter_map(Result::ok)
        .collect()
}

fn count_matches(rotations: &[Rotation]) -> (i64, i64) {
    let mut current = START;

    let mut first_count = 0;
    let mut second_count = 0;

    for rotation in rotations {
        // normalize some rotation values
        let amount = rotation.amount.max(0);
        let remainder = amount % SIZE;

        let delta = match rotation.direction {
            Direction::Left => -remainder,
            Direction::Right => remainder,
        };

        // calculate basic click count
        second_count += amount / SIZE;

        // some clicks are not included in the division
        let distance_to_zero = match rotation.direction {
            Direction::Left => {
                if current == MATCH {
                    SIZE
                } else {
                    current
                }
            }
            Direction::Right => SIZE - current,
        };
        if remainder >= distance_to_zero {
            second_count += 1;
        }

        // apply rotation by positive remainder calculation
        current = (current + delta).rem_euclid(SIZE);

        // check if current position matches
        if current == MATCH {
            first_count += 1;
        }
    }

    (first_count, second_count)
}

fn main() {
    // parse input file
    let rotations = parse_from_file();

    // first & second part
    let (first_count, second_count) = count_matches(&rotations);
    println!("actual password for the door: {first_count}");
    println!("actual password for the door, for reals: {second_count}");
}
