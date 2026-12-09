use std::collections::{HashMap, VecDeque, hash_map::Entry::Vacant};

#[derive(Debug)]
pub enum Instruction {
    // [9]
    AddNumber(i64),
    // [*9]
    Multiply(i64),
    // [/9]
    Divide(i64),
    // [9->1]
    Replace(i64, i64),
    // [oct]
    Octalify,
    // [bksp]
    Backspace,
}

impl Instruction {
    fn run(&self, original: i64) -> i64 {
        match self {
            Instruction::AddNumber(n) => original * 10 + n,
            Instruction::Multiply(n) => original * n,
            Instruction::Divide(n) => original / n,
            Instruction::Replace(from, to) => {
                let as_string = original.to_string();
                let new_string = as_string.replace(&from.to_string(), &to.to_string());
                new_string.parse().unwrap_or_default()
            }
            Instruction::Octalify => {
                let octo_string = format!("{original:o}");
                octo_string.parse().unwrap_or_default()
            }
            Instruction::Backspace => original / 10,
        }
    }
}

#[derive(Debug)]
struct MicroWave {
    instructions: Vec<Instruction>,
}

fn parse_instruction(label: &str) -> Instruction {
    match label {
        "oct" => Instruction::Octalify,
        "bksp" => Instruction::Backspace,
        _ => {
            if let Some(value) = label.strip_prefix('/') {
                // handle prefix
                let number = value.parse().unwrap_or_default();
                Instruction::Divide(number)
            } else if let Some(value) = label.strip_prefix('*') {
                // handle prefix
                let number = value.parse().unwrap_or_default();
                Instruction::Multiply(number)
            } else if label.contains("->") {
                // handle split
                let parts: Vec<&str> = label.split("->").collect();

                let from = parts[0].parse().unwrap_or_default();
                let to = parts[1].parse().unwrap_or_default();
                Instruction::Replace(from, to)
            } else {
                // handle lone number
                let number = label.parse().unwrap_or_default();
                Instruction::AddNumber(number)
            }
        }
    }
}

fn parse_from_file() -> MicroWave {
    let input = std::fs::read_to_string("input.txt").unwrap();

    // setup for iteration
    let mut instructions = Vec::new();

    for line in input.lines() {
        // split along whitespace first
        for block in line.split_whitespace() {
            if block.starts_with('[') && block.ends_with(']') {
                let label = &block[1..block.len() - 1];
                let instruction = parse_instruction(label);
                instructions.push(instruction);
            }
        }
    }

    MicroWave { instructions }
}

fn check_presses(microwave: &MicroWave, three_mode: bool) -> i64 {
    // setup for iteration
    let mut reached = HashMap::new();
    let mut queue = VecDeque::new();
    queue.push_back((0, 0));

    while let Some((value, presses)) = queue.pop_front() {
        // mark as reached
        if let Vacant(entry) = reached.entry(value) {
            entry.insert(presses);
        } else {
            continue;
        }

        if three_mode && presses >= 3 {
            continue;
        }

        // continue with instructions
        for instruction in &microwave.instructions {
            let tmp = instruction.run(value);

            if three_mode || tmp <= 9999 {
                queue.push_back((tmp, presses + 1));
            }
        }
    }

    reached.keys().sum()
}

fn main() {
    // parse from input file
    let microwave = parse_from_file();

    // first part
    let first_result = check_presses(&microwave, true);
    println!("numbers reachable by three presses: {first_result}");

    // second part
    let second_result = check_presses(&microwave, false);
    println!("numbers reachable by all presses: {second_result}");
}
