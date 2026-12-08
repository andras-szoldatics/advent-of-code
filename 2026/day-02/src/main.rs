use std::{collections::HashMap, iter::repeat_n};

type Color = i8;

fn parse_from_file() -> Vec<Color> {
    let mut program = Vec::new();
    let input = std::fs::read_to_string("input.txt").unwrap();

    for line in input.lines() {
        for char in line.chars() {
            let ix = match char {
                'r' => 0,
                'o' => 1,
                'y' => 2,
                'g' => 3,
                'b' => 4,
                'v' => 5,
                _ => continue,
            };

            program.push(ix);
        }
    }

    program
}

fn run_program(program: &[Color]) -> i64 {
    let mut current = 0;
    let mut steps = 0;

    for &target in program {
        // calculate wrap-around distance on 6 values
        let distance = if target > current {
            target - current
        } else {
            (target + 6) - current
        };

        // add distance, change state
        steps += i64::from(distance);
        current = target % 6;
    }

    steps
}

fn reorder_program(original: Vec<Color>) -> Vec<Color> {
    // collect the counts of each color
    let mut counts = HashMap::new();
    for color in original {
        *counts.entry(color).or_default() += 1;
    }

    // setup for iteration
    let mut program = Vec::new();
    let mut current = 0;

    // reassemble the program
    while !counts.is_empty() {
        // find the longest inbetween steps
        let mut target = (0, 0);
        let mut longest = 0;

        for (&color, &count) in &counts {
            // calculate wrap-around distance on 6 values
            let distance = if color > current {
                color - current
            } else {
                (color + 6) - current
            };

            if longest < distance {
                // update longest values
                target = (color, count);
                longest = distance;
            }
        }

        // fill out the program
        let elements = repeat_n(target.0, target.1);
        program.extend(elements);

        // remove from tally
        counts.remove(&target.0);

        // move the robot
        current = target.0;
    }

    program
}

fn main() {
    // parse from input file
    let program = parse_from_file();

    // first part
    let steps = run_program(&program);
    println!("# of steps taken during the program: {steps}");

    // second part
    let long_program = reorder_program(program);
    let long_steps = run_program(&long_program);
    println!("# of steps taken during the long program: {long_steps}");
}
