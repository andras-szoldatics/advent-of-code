use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet, VecDeque},
    hash::Hash,
    ops::Not,
};

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash, Debug)]
enum Direction {
    North,
    East,
    South,
    West,
}

impl Not for Direction {
    type Output = Self;

    fn not(self) -> Self::Output {
        match self {
            Direction::North => Direction::South,
            Direction::East => Direction::West,
            Direction::South => Direction::North,
            Direction::West => Direction::East,
        }
    }
}

const DIRECTIONS: [Direction; 4] = [
    Direction::North,
    Direction::East,
    Direction::South,
    Direction::West,
];

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash, Debug)]
struct Position {
    r: i64,
    c: i64,
}

impl From<Direction> for Position {
    fn from(value: Direction) -> Self {
        match value {
            Direction::North => Self { r: -1, c: 0 },
            Direction::East => Self { r: 0, c: 1 },
            Direction::South => Self { r: 1, c: 0 },
            Direction::West => Self { r: 0, c: -1 },
        }
    }
}

impl Position {
    fn shift(&self, direction: Direction) -> Self {
        let delta = Position::from(direction);
        Self {
            r: self.r + delta.r,
            c: self.c + delta.c,
        }
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
struct Key {
    level: usize,
    from: Direction,
    to: Direction,
}

#[derive(Debug, Default)]
struct Room {
    // direct data
    id: char,
    walls: HashSet<Position>,
    expansion: HashMap<Position, char>,
    length: i64,
    // lookup data for recursive rooms
    minimal_steps: HashMap<Key, usize>,
}

impl Room {
    fn get_waypoints(&self) -> HashMap<Position, Direction> {
        let mut waypoints = HashMap::new();
        let last = self.length - 1;
        let half = last / 2;

        // generate 4 waypoints, each edge at a halfway point
        waypoints.insert(Position { r: 0, c: half }, Direction::North);
        waypoints.insert(Position { r: half, c: last }, Direction::East);
        waypoints.insert(Position { r: last, c: half }, Direction::South);
        waypoints.insert(Position { r: half, c: 0 }, Direction::West);

        waypoints
    }
}

fn parse_expansion(block_2: &str) -> HashMap<Position, char> {
    let mut expansion = HashMap::new();
    let mut cursor = Position { r: 0, c: 0 };

    for line in block_2.lines() {
        for value in line.chars() {
            expansion.insert(cursor, value);

            // shift cursor
            cursor.c += 1;
        }

        // shift cursor
        cursor.r += 1;
        cursor.c = 0;
    }

    expansion
}

fn parse_walls(block_3: &str) -> HashSet<Position> {
    let mut walls = HashSet::new();
    let mut cursor = Position { r: 0, c: 0 };

    for line in block_3.lines() {
        for value in line.chars() {
            if value == '#' {
                walls.insert(cursor);
            }

            // shift cursor
            cursor.c += 1;
        }

        // shift cursor
        cursor.r += 1;
        cursor.c = 0;
    }

    walls
}

fn parse_from_file() -> HashMap<char, Room> {
    let input = std::fs::read_to_string("input.txt").unwrap();
    let mut rooms = HashMap::new();

    let mut blocks = input.split("\n\n");
    while let Some(block_1) = blocks.next() {
        // first block contains id
        let id = block_1
            .split_once('\"')
            .and_then(|(_, rest)| rest.chars().next())
            .expect("expected id");

        // the next block describes the expansion
        let block_2 = blocks.next().unwrap_or_default();
        let expansion = parse_expansion(block_2);

        // setup for maze parsing
        let block_3 = blocks.next().unwrap_or_default();
        let walls = parse_walls(block_3);

        // find the largest position as length
        let length = walls.iter().fold(0, |acc, pos| acc.max(pos.r).max(pos.c)) + 1;

        // assemble the room proper
        let room = Room {
            id,
            walls,
            expansion,
            length,
            ..Default::default()
        };

        rooms.insert(id, room);
    }

    rooms
}

fn calculate_over_maze(room: &mut Room) {
    let waypoints = room.get_waypoints();

    for (&start_position, &start_direction) in &waypoints {
        // setup for iteration
        let mut visited = HashMap::new();
        let mut queue = VecDeque::new();
        queue.push_back((start_position, 0));

        while let Some((current_position, steps)) = queue.pop_front() {
            // check current position for cached values
            if visited.contains_key(&current_position) {
                continue;
            }

            visited.insert(current_position, steps);

            // here, BFS quarantees shortest path visits first
            if let Some(&next_direction) = waypoints.get(&current_position)
                && next_direction != start_direction
            {
                // assemble key for minimal_steps lookup
                let key = Key {
                    level: 0,
                    from: start_direction,
                    to: next_direction,
                };

                // add one extra step to move to the next maze
                room.minimal_steps.insert(key, steps);
            }

            // continue the path, if possible
            for direction in DIRECTIONS {
                let next_position = current_position.shift(direction);

                // filter for board dimensions
                if next_position.r < 0
                    || next_position.c < 0
                    || next_position.r >= room.length
                    || next_position.c >= room.length
                {
                    continue;
                }

                // filter for walls and backtracking
                if !room.walls.contains(&next_position) && !visited.contains_key(&next_position) {
                    queue.push_back((next_position, steps + 1));
                }
            }
        }
    }
}

fn calculate_over_recursion(rooms: &mut HashMap<char, Room>, depth: usize) {
    if depth == 0 {
        return;
    }

    let mut room_minimal_steps = HashMap::new();
    for start_room in rooms.values() {
        // setup for iteration
        let waypoints = start_room.get_waypoints();
        let mut minimal_steps = HashMap::new();

        // we start from all the waypoints, similar to above
        for (&start_position, &start_entrance) in &waypoints {
            // setup for iteration
            let mut visited = HashMap::new();
            let mut queue = BinaryHeap::new();
            queue.push(Reverse((0, start_position, start_entrance)));

            while let Some(Reverse((steps, current_position, current_entrance))) = queue.pop() {
                // check current entrance for cached values
                let cursor = (current_position, current_entrance);
                if visited.contains_key(&cursor) {
                    continue;
                }

                visited.insert(cursor, steps);

                // here, Dijkstra's algorithm quarantees shortest path visits first
                if let Some(&next_entrance) = waypoints.get(&current_position)
                    && next_entrance != start_entrance
                    && next_entrance == current_entrance
                {
                    // assemble key for minimal_steps lookup
                    let key = Key {
                        level: depth,
                        from: start_entrance,
                        to: next_entrance,
                    };

                    // mark as the best path found
                    minimal_steps.insert(key, steps);
                }

                // retrieve short-hands for further pathing values
                let value = start_room
                    .expansion
                    .get(&current_position)
                    .copied()
                    .expect("missing expansion");
                let current_room = rooms.get(&value).expect("missing room");

                // continue the path if possible
                for next_entrance in DIRECTIONS {
                    // filter out the obvious loop
                    if next_entrance == current_entrance {
                        continue;
                    }

                    // first check for crossings within a cell
                    let key = Key {
                        level: depth - 1,
                        from: current_entrance,
                        to: next_entrance,
                    };
                    let Some(&minimal_steps) = current_room.minimal_steps.get(&key) else {
                        continue;
                    };

                    // same position, different entrance
                    let inside_cursor = (current_position, next_entrance);
                    let inside_steps = minimal_steps + steps;

                    // check for validity
                    if !visited.contains_key(&inside_cursor) {
                        queue.push(Reverse((inside_steps, inside_cursor.0, inside_cursor.1)));
                    }

                    // different position, reversed entrance
                    let outside_cursor = (current_position.shift(next_entrance), !next_entrance);
                    let outside_steps = inside_steps + 1;

                    // filter for board dimensions && validity
                    if outside_cursor.0.r >= 0
                        && outside_cursor.0.r < start_room.length
                        && outside_cursor.0.c >= 0
                        && outside_cursor.0.c < start_room.length
                        && !visited.contains_key(&outside_cursor)
                    {
                        queue.push(Reverse((outside_steps, outside_cursor.0, outside_cursor.1)));
                    }
                }
            }
        }

        // merge minimal_steps into room_minimal_steps
        room_minimal_steps.insert(start_room.id, minimal_steps);
    }

    // merge after borrow ends
    for (id, minimal_steps) in room_minimal_steps {
        let room = rooms.get_mut(&id).expect("missing room");

        for (key, steps) in minimal_steps {
            room.minimal_steps.insert(key, steps);
        }
    }
}

const TARGET_DEPTH: usize = 9;

fn main() {
    // parse input from file, similarly to 2025, the real input has some patterns
    let mut rooms = parse_from_file();

    // first & only part
    for room in rooms.values_mut() {
        calculate_over_maze(room);
    }

    for depth in 1..=TARGET_DEPTH {
        calculate_over_recursion(&mut rooms, depth);
    }

    // find the total steps to cross from WEST to EAST
    let key = Key {
        level: TARGET_DEPTH,
        from: Direction::West,
        to: Direction::East,
    };
    let total_steps = rooms
        .get(&'T')
        .and_then(|room| room.minimal_steps.get(&key))
        .copied()
        .expect("missing WEST-to-EAST route for room T");
    println!("total steps to cross from WEST to EAST: {total_steps}");
}
