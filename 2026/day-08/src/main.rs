#[derive(Debug)]
struct Crypto {
    seed: String,
    start: usize,
    length: usize,
}

fn parse_from_file() -> Crypto {
    let input = std::fs::read_to_string("input.txt").unwrap();
    let blocks = input.split_whitespace().collect::<Vec<_>>();

    // just get the blocks, no fancy parsing
    let seed = blocks[1].to_string();
    let start = blocks[4].parse().unwrap();
    let length = blocks[7].parse().unwrap();

    Crypto {
        seed,
        start,
        length,
    }
}

fn find_past_character(seed: &[u8], original: usize) -> char {
    let mut cursor = original;

    while cursor >= seed.len() {
        // determine the iteration step for this index
        // shift index to padded index
        let ix = cursor - seed.len();

        // solve: step^2 + step - 2*ix = 0
        let delta = 1 + 8 * ix;
        let formulae = (delta.isqrt() - 1) / 2;

        // shift for actual step, because of isqrt()
        let step = formulae + 1;

        // work out the index of the last index during that step
        let last_index = seed.len() + step * (step + 1) / 2 - 1;

        // now we can map the current index
        let mapped_index = last_index - cursor;
        cursor = step + mapped_index - 1;
    }

    seed[cursor] as char
}

fn generate_password(crypto: &Crypto, delta: usize) -> String {
    let mut password = String::new();

    for ix in 0..crypto.length {
        // handle indexing: 0 based, add delta, etc.
        let original = crypto.start + ix + delta - 1;

        let char = find_past_character(crypto.seed.as_bytes(), original);
        password.push(char);
    }

    password
}

fn main() {
    // parse input from file, presuming ASCII characters
    let crypto = parse_from_file();

    // first part
    let first_password = generate_password(&crypto, 0);
    println!("the secure password is: {first_password}");

    // second part
    let second_password = generate_password(&crypto, 100_000_000_000_000);
    println!("the secure password is, for reals: {second_password}");
}
