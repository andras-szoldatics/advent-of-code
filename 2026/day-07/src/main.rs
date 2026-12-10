use std::collections::HashMap;

use good_lp::{
    Expression, ProblemVariables, Solution, SolverModel, Variable, microlp,
    solvers::microlp::{MicroLpProblem, MicroLpSolution},
    variable,
};

#[derive(Copy, Clone)]
struct Place {
    x: Variable,
    y: Variable,
}

#[derive(Default)]
struct TreasureMap {
    places: HashMap<String, Place>,
}

impl TreasureMap {
    fn get_or_create_place(&mut self, name: &str, variables: &mut ProblemVariables) -> Place {
        let entry = self.places.entry(name.to_string());

        match entry {
            std::collections::hash_map::Entry::Occupied(occupied) => *occupied.into_mut(),
            std::collections::hash_map::Entry::Vacant(vacant) => {
                let x = variables.add(variable());
                let y = variables.add(variable());
                let place = Place { x, y };

                vacant.insert(place);
                place
            }
        }
    }
}

fn parse_from_file() -> (TreasureMap, MicroLpProblem) {
    let input = std::fs::read_to_string("input.txt").unwrap();
    let mut treasure_map = TreasureMap::default();
    let mut variables = ProblemVariables::new();

    let mut constraints = Vec::new();

    for line in input.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();

        match parts.as_slice() {
            [place, "is", "at", value] => {
                // retrieve relevant data
                let place = treasure_map.get_or_create_place(place, &mut variables);
                let blocks = value.split_once(',').unwrap();

                let value_x = blocks.0.parse::<f64>().unwrap();
                let value_y = blocks.1.parse::<f64>().unwrap();

                // generate expressions
                let expression_x = Expression::from(place.x);
                let expression_y = Expression::from(place.y);

                // constraint for first coordinate
                let constraint_x = expression_x.eq(value_x);
                constraints.push(constraint_x);

                // constraint for second coordinate
                let constraint_y = expression_y.eq(value_y);
                constraints.push(constraint_y);
            }
            [place, "is", delta, "from", from_place] => {
                // retrieve relevant data
                let place = treasure_map.get_or_create_place(place, &mut variables);
                let from_place = treasure_map.get_or_create_place(from_place, &mut variables);
                let blocks = delta.split_once(',').unwrap();

                let delta_x = blocks.0.parse::<f64>().unwrap();
                let delta_y = blocks.1.parse::<f64>().unwrap();

                // generate expressions
                let expression_x = from_place.x + delta_x;
                let expression_y = from_place.y + delta_y;

                // constraint for first coordinate
                let constraint_x = expression_x.eq(place.x);
                constraints.push(constraint_x);

                // constraint for second coordinate
                let constraint_y = expression_y.eq(place.y);
                constraints.push(constraint_y);
            }
            [place, "is", "between", from_place, "and", to_place] => {
                // retrieve relevant data
                let place = treasure_map.get_or_create_place(place, &mut variables);
                let from_place = treasure_map.get_or_create_place(from_place, &mut variables);
                let to_place = treasure_map.get_or_create_place(to_place, &mut variables);

                // generate expressions
                let expression_x = (from_place.x + to_place.x) / 2;
                let expression_y = (from_place.y + to_place.y) / 2;

                // constraint for first coordinate
                let constraint_x = expression_x.eq(place.x);
                constraints.push(constraint_x);

                // constraint for second coordinate
                let constraint_y = expression_y.eq(place.y);
                constraints.push(constraint_y);
            }
            _ => panic!("unexpected line format: {line}"),
        }
    }

    // create the basic model to solve
    let mut problem = variables.minimise(0).using(microlp);

    // add constraints
    for constraint in constraints {
        problem.add_constraint(constraint);
    }

    (treasure_map, problem)
}

fn read_value(treasure_map: &TreasureMap, solution: &MicroLpSolution, place: &str) -> (f64, f64) {
    let place = treasure_map.places.get(place).unwrap();

    let x = solution.value(place.x);
    let y = solution.value(place.y);

    (x, y)
}

fn main() {
    // parse input from file
    let (treasure_map, problem) = parse_from_file();

    // solve for all variables, just in case
    let solution = problem.solve().unwrap();

    // get the coordinates of the shovel
    let first_value = read_value(&treasure_map, &solution, "SHOVEL");
    println!(
        "location of the shovel: {:.0},{:.0}",
        first_value.0, first_value.1
    );

    // get the coordinates of the treasure
    let second_value = read_value(&treasure_map, &solution, "X");
    println!(
        "location of the treasure: {:.0},{:.0}",
        second_value.0, second_value.1
    );
}
