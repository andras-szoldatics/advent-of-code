use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet, VecDeque, hash_map::Entry::Vacant},
};

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash, Debug, Default)]
struct Position {
    r: i64,
    c: i64,
}

const DIRECTIONS: &[Position] = &[
    Position { r: -1, c: 0 },
    Position { r: 1, c: 0 },
    Position { r: 0, c: -1 },
    Position { r: 0, c: 1 },
];

#[derive(Debug, Default)]
struct Shelter {
    position: Position,
    paths: HashMap<Position, usize>,
}

#[derive(Debug, Default)]
struct Region {
    walls: HashSet<Position>,
    shelters: Vec<Shelter>,
    robots: Vec<Position>,
}

impl Region {
    fn process_shelter(&mut self, ix: usize) {
        // retrieve short-hands
        let shelter = &mut self.shelters[ix];
        let paths = &mut shelter.paths;

        // setup for iteration
        let mut queue = VecDeque::new();
        queue.push_back((shelter.position, 0));

        // run some BFS
        while let Some((pos, dist)) = queue.pop_front() {
            if let Vacant(entry) = paths.entry(pos) {
                entry.insert(dist);

                for direction in DIRECTIONS {
                    let next = Position {
                        r: pos.r + direction.r,
                        c: pos.c + direction.c,
                    };

                    if !self.walls.contains(&next) {
                        queue.push_back((next, dist + 1));
                    }
                }
            }
        }
    }

    fn process_shelters(&mut self) {
        for ix in 0..self.shelters.len() {
            self.process_shelter(ix);
        }
    }

    fn lookup_paths(&mut self) -> usize {
        let mut total_instructions = 0;

        for robot in &self.robots {
            // presume: 1 shelter -> 1 robot, even if mismatched ix
            for shelter in &self.shelters {
                if let Some(instructions) = shelter.paths.get(robot) {
                    total_instructions += instructions;
                }
            }
        }

        total_instructions
    }
}

fn parse_region(block: &str) -> Region {
    // setup for iteration
    let mut region = Region::default();
    let mut cursor = Position { r: 0, c: 0 };
    let lines = block.lines();

    for line in lines {
        for char in line.chars() {
            match char {
                '#' => {
                    region.walls.insert(cursor);
                }
                '@' => region.robots.push(cursor),
                'S' => {
                    let shelter = Shelter {
                        position: cursor,
                        ..Default::default()
                    };
                    region.shelters.push(shelter);
                }
                _ => {}
            }

            // shift cursor
            cursor.c += 1;
        }

        // shift cursor
        cursor.r += 1;
        cursor.c = 0;
    }

    region
}

fn parse_from_file() -> Vec<Region> {
    let input = std::fs::read_to_string("input.txt").unwrap();
    let blocks = input.split("\n\n");

    blocks.map(parse_region).collect()
}

fn find_shared_instructions(region: &Region) -> usize {
    // collect starting positions
    let robots = region.robots.clone();

    // setup filter for robot positions
    let mut best_positions = HashMap::new();

    // setup for iteration
    let mut queue = BinaryHeap::new();
    queue.push(Reverse((0, 0, robots)));

    while let Some(Reverse((_, steps, robots))) = queue.pop() {
        // check in cache
        if let Some(cached_steps) = best_positions.get(&robots)
            && *cached_steps <= steps
        {
            continue;
        }

        // try to move all them robots
        for direction in DIRECTIONS {
            let mut next_robots = robots.clone();

            for robot in &mut next_robots {
                // check if the robot can move in this direction
                let next = Position {
                    r: robot.r + direction.r,
                    c: robot.c + direction.c,
                };

                if !region.walls.contains(&next) {
                    robot.r = next.r;
                    robot.c = next.c;
                }
            }

            // re-calculate heuristic score
            let mut heuristics = 0;

            for robot in &next_robots {
                for shelter in &region.shelters {
                    if let Some(path) = shelter.paths.get(robot) {
                        heuristics = heuristics.max(*path);
                    }
                }
            }

            if heuristics == 0 {
                return steps + 1;
            }

            // add branching node to queue
            queue.push(Reverse((heuristics + steps + 1, steps + 1, next_robots)));
        }

        // mark as part of the cached state
        best_positions.insert(robots, steps);
    }

    0
}

fn main() {
    // parse input from file
    let mut regions = parse_from_file();

    // first part
    let mut first_totals = Vec::new();

    // pre-process / solve the regions
    for region in &mut regions {
        region.process_shelters();

        let total = region.lookup_paths();
        first_totals.push(total);
    }

    let first_number = first_totals.iter().product::<usize>();
    println!("the signal strength of the instructions: {first_number}");

    // second part
    let mut second_totals = Vec::new();

    // solve the regions
    for region in &regions {
        let shared = find_shared_instructions(region);
        second_totals.push(shared);
    }

    let second_number = second_totals.iter().product::<usize>();
    println!("the signal strength of the shared instructions: {second_number}");
}
