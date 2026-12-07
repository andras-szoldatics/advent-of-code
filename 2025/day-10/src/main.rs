use std::collections::{HashSet, VecDeque};

use good_lp::{Expression, ProblemVariables, Solution, SolverModel, Variable, microlp, variable};

#[derive(Debug, Default)]
struct Machine {
    // wiring for the light buttons
    light_target: i32,
    light_buttons: Vec<i32>,
    // wiring for the joltage buttons
    joltage_target: Vec<i32>,
    joltage_buttons: Vec<Vec<i32>>,
}

fn parse_line(line: &str) -> Machine {
    let blocks = line.split_whitespace().collect::<Vec<_>>();

    // parse the bit flags from first block
    let first_block = blocks.first().unwrap();
    let mut light_target = 0;

    for entry in first_block.chars().rev() {
        // pattern: [.###.#]
        match entry {
            '.' => light_target *= 2,
            '#' => {
                light_target *= 2;
                light_target += 1;
            }
            _ => {}
        }
    }

    // setup for iteration
    let mut light_buttons = Vec::new();
    let mut joltage_buttons = Vec::new();

    // parse button wire flags from middle blocks
    for block in &blocks[1..blocks.len() - 1] {
        // check for a ( ) block
        if !block.starts_with('(') || !block.ends_with(')') {
            continue;
        }

        // extract the list of numbers
        let inner = &block[1..block.len() - 1];
        let numbers = inner
            .split(',')
            .filter_map(|n| n.parse::<i64>().ok())
            .collect::<Vec<_>>();

        // assemble bit mask for wiring
        let mut light_wiring = 0;
        let mut joltage_wiring = Vec::new();

        for n in &numbers {
            // handle light flag
            light_wiring |= 1 << n;

            // handle joltage placement
            let Ok(length) = usize::try_from(*n) else {
                continue;
            };

            if length < joltage_wiring.len() {
                joltage_wiring[length] = 1;
            } else {
                joltage_wiring.resize(length + 1, 0);
                joltage_wiring[length] = 1;
            }
        }

        // add current wiring to buttons
        light_buttons.push(light_wiring);
        joltage_buttons.push(joltage_wiring);
    }

    // parse the joltage targets
    let last_block = blocks.last().unwrap();
    let mut joltage_target = Vec::new();

    // check for a { } block
    if last_block.starts_with('{') && last_block.ends_with('}') {
        joltage_target = last_block[1..last_block.len() - 1]
            .split(',')
            .map(|n| n.parse().unwrap())
            .collect();
    }

    Machine {
        light_target,
        light_buttons,
        joltage_target,
        joltage_buttons,
    }
}

fn parse_from_file() -> Vec<Machine> {
    let mut machines = Vec::new();

    let content = std::fs::read_to_string("input.txt").unwrap();
    for line in content.lines() {
        machines.push(parse_line(line));
    }

    machines
}

fn find_shortest_light(machine: &Machine) -> Option<i64> {
    // temporary storage
    let mut found = HashSet::new();
    let mut queue = VecDeque::new();
    let mut best_combo = None;

    // initialize queue, 0 presses -> 0b0000... state
    queue.push_back((0, 0));

    // do some BFS with basic filtering
    while let Some((presses, state)) = queue.pop_front() {
        // check for reaching a target
        if state == machine.light_target {
            best_combo = Some(presses);
            break;
        }

        // filter out already found states
        if found.contains(&state) {
            continue;
        }

        // mark current state as found
        found.insert(state);

        // split current state with the buttons
        for button in &machine.light_buttons {
            let next_state = state ^ button;
            queue.push_back((presses + 1, next_state));
        }
    }

    best_combo
}

fn find_shortest_joltage(machine: &Machine) -> Option<i64> {
    // hurray for rust crates! specifically: good_lp
    // define my variables
    let mut variables = ProblemVariables::new();
    let presses: Vec<Variable> = (0..machine.joltage_buttons.len())
        .map(|_| variables.add(variable().min(0).integer()))
        .collect();

    // we are looking for the minimum number of presses to reach the target
    let objective: Expression = presses.iter().sum();

    // create the basic model to solve
    let mut problem = variables.minimise(objective).using(microlp);

    // add the equality constraints
    for (i, target) in machine.joltage_target.iter().enumerate() {
        let total_for_counter: Expression = presses
            .iter()
            .zip(&machine.joltage_buttons)
            .filter_map(|(press, wiring)| (wiring.get(i) == Some(&1)).then_some(press))
            .sum();

        problem.add_constraint(total_for_counter.eq(f64::from(*target)));
    }

    // solve the problem
    let solution = problem.solve().ok()?;

    // gather the total of the results
    let total: f64 = presses.into_iter().map(|v| solution.value(v)).sum();

    // on another note, I hate floating point numbers
    #[allow(clippy::cast_possible_truncation)]
    Some(total as i64)
}

fn main() {
    // parse input from file
    let machines = parse_from_file();

    // first part
    let first_total = machines
        .iter()
        .map(|m| find_shortest_light(m).unwrap())
        .sum::<i64>();
    println!("fewest light buttons to configure all machines: {first_total}");

    // second part
    let second_total = machines
        .iter()
        .map(|m| find_shortest_joltage(m).unwrap())
        .sum::<i64>();
    println!("fewest joltage buttons to activate all machines: {second_total}");
}
