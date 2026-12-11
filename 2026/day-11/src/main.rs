use std::{ops::Range};

fn intersect_ranges(a: &Range<i64>, b: &Range<i64>) -> Option<Range<i64>> {
    // how is this not a function in std::?
    let start = a.start.max(b.start);
    let end = a.end.min(b.end);

    if start < end {
        Some(start..end)
    } else {
        None
    }
}

#[derive(Debug, Default)]
enum Instruction {
    #[default]
    None,
    AddAssign(i64),
    InvertOn(i64),
}

#[derive(Debug, Default)]
enum Condition {
    #[default]
    None,
    LessThan(i64),
    MoreThan(i64),
}

#[derive(Debug, Default)]
struct Code {
    instruction: Instruction,
    condition: Condition,
}

impl Code {
    fn process(&self, original: i64) -> i64 {
        // check initial condition
        let skip = match self.condition {
            Condition::LessThan(value) => original >= value,
            Condition::MoreThan(value) => original <= value,
            Condition::None => false,
        };

        if skip {
            return original;
        }

        // execute instruction
        match self.instruction {
            Instruction::None => original,
            Instruction::AddAssign(value) => original + value,
            Instruction::InvertOn(value) => value - original,
        }
    }

    fn reverse_once(&self, result: &Range<i64>) -> Range<i64> {
        let (start, end) = match &self.instruction {
            Instruction::None => (result.start, result.end),
            Instruction::AddAssign(value) => (result.start - *value, result.end - *value),
            Instruction::InvertOn(value) => (*value - result.end + 1, *value - result.start + 1),
        };

        // ignore clamping, for now
        start..end
    }

    fn reverse(&self, result: &Range<i64>) -> Vec<Range<i64>> {
        let (execute_range, skip_range) = match &self.condition {
            Condition::None => (i64::MIN..i64::MAX, 0..0),
            Condition::LessThan(value) => (i64::MIN..*value, *value..i64::MAX),
            Condition::MoreThan(value) => {
                let threshold = value.saturating_add(1);
                (threshold..i64::MAX, i64::MIN..threshold)
            },
        };

        let mut inputs = Vec::new();

        // results in the skipped range are unchanged
        if let Some(skipped) = intersect_ranges(result, &skip_range) {
            inputs.push(skipped);
        }

        // compute the original values
        let originals = self.reverse_once(result);
        if let Some(kept) = intersect_ranges(&originals, &execute_range) {
            inputs.push(kept);
        }

        inputs
    }
}

fn parse_from_file() -> Vec<Code> {
    let input = std::fs::read_to_string("input.txt").unwrap();
    let mut program = Vec::new();

    for line in input.lines() {
        let blocks = line.split_whitespace().collect::<Vec<_>>();

        // parse basic instruction
        let instruction = match blocks.as_slice() {
            ["acc", "=", "acc", "+", value, ..] => {
                let number = value.parse::<i64>().unwrap();
                Instruction::AddAssign(number)
            }
            ["acc", "=", value, "-", "acc", ..] => {
                let number = value.parse::<i64>().unwrap();
                Instruction::InvertOn(number)
            }
            _ => Instruction::None,
        };

        // parse conditionals
        let condition = match blocks.as_slice() {
            [.., "if", "acc", "<", value] => {
                let number = value.parse::<i64>().unwrap();
                Condition::LessThan(number)
            }
            [.., "if", "acc", ">", value] => {
                let number = value.parse::<i64>().unwrap();
                Condition::MoreThan(number)
            }
            _ => Condition::None,
        };

        // assemble code
        let code = Code {
            instruction,
            condition,
        };
        program.push(code);
    }

    program
}

fn run_program_top_down(program: &[Code]) -> i64 {
    let mut acc = 2026;

    for code in program {
        acc = code.process(acc);
    }

    acc
}

fn find_inputs_for_program(program: &[Code]) -> Vec<Range<i64>> {
    let start = 2026i64..2027i64;
    let mut results = vec![start];

    for code in program.iter().rev() {
        let mut next_results = Vec::new();

        // work backwards through the results
        for result in &results {
            let tmp = code.reverse(result);
            next_results.extend(tmp);
        }

        // shift results around
        results = next_results;

        // sort & deduplicate overlapping ranges
        results.sort_by_key(|r| r.start);
        results.dedup_by(|x, y| {
            if y.end >= x.start {
                y.end = y.end.max(x.end);
                true
            } else {
                false
            }
        });
    }

    results
}

fn main() {
    // parse from input file
    let program = parse_from_file();

    // first part
    let result = run_program_top_down(&program);
    println!("output of the program for the input = 2026: {result}");

    // second part
    let inputs = find_inputs_for_program(&program);
    let actual_count = inputs.iter().map(|r| r.end - r.start).sum::<i64>();
    println!("# of inputs for the final value = 2026: {actual_count}");
}
