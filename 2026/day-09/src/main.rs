use std::collections::{HashMap, HashSet, VecDeque};

#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
struct Position {
    r: i64,
    c: i64,
}

// opposing direction indices add up to 3
const DIRECTIONS: [(i64, i64); 4] = [
    // above, left, right, below
    (-1, 0),
    (0, -1),
    (0, 1),
    (1, 0),
];

#[derive(Copy, Clone, Eq, PartialEq, Debug, Default)]
enum Trace {
    #[default]
    None,
    Vertical,
    Horizontal,
    AboveLeft,
    AboveRight,
    BelowLeft,
    BelowRight,
    Obstruction,
}

impl Trace {
    fn links(self) -> [bool; 4] {
        // above, left, right, below
        match self {
            Trace::None => [true; 4],
            Trace::Vertical => [true, false, false, true],
            Trace::Horizontal => [false, true, true, false],
            Trace::BelowRight => [false, false, true, true],
            Trace::BelowLeft => [false, true, false, true],
            Trace::AboveRight => [true, false, true, false],
            Trace::AboveLeft => [true, true, false, false],
            Trace::Obstruction => [false; 4],
        }
    }

    fn is_pipe(self) -> bool {
        !matches!(self, Trace::None | Trace::Obstruction)
    }

    fn cost(self) -> i64 {
        match self {
            Trace::Vertical => 2,
            Trace::Horizontal => 3,
            Trace::BelowRight => 5,
            Trace::BelowLeft => 7,
            Trace::AboveRight => 11,
            Trace::AboveLeft => 13,
            _ => 0,
        }
    }
}

#[derive(Debug)]
struct MainBoard {
    entries: HashMap<Position, Trace>,
}

impl MainBoard {
    fn fill_in_trace(&mut self, position: &Position) -> bool {
        let Some(original) = self.entries.get(position) else {
            return false;
        };

        if *original != Trace::None {
            return false;
        }

        let (possible, incoming) = self.neighbor_links(position);
        let Some(links) = Self::select_links(possible, incoming) else {
            return false;
        };

        // determine trace based on the selected directions
        let trace = match links {
            [true, false, false, true] => Trace::Vertical,
            [false, true, true, false] => Trace::Horizontal,
            [true, true, false, false] => Trace::AboveLeft,
            [true, false, true, false] => Trace::AboveRight,
            [false, true, false, true] => Trace::BelowLeft,
            [false, false, true, true] => Trace::BelowRight,
            _ => {
                return false;
            }
        };

        // hand-off with final value
        self.replace_trace(position, trace);

        true
    }

    fn replace_trace(&mut self, position: &Position, trace: Trace) {
        if let Some(entry) = self.entries.get_mut(position)
            && *entry == Trace::None
        {
            *entry = trace;
        }
    }

    fn neighbor_links(&self, position: &Position) -> ([bool; 4], [bool; 4]) {
        let mut possible = [false; 4];
        let mut incoming = [false; 4];

        for (ix, delta) in DIRECTIONS.iter().enumerate() {
            let neighbor = Position {
                r: position.r + delta.0,
                c: position.c + delta.1,
            };

            if let Some(adjacent) = self.entries.get(&neighbor) {
                let link = adjacent.links()[3 - ix];
                possible[ix] = link;
                incoming[ix] = link && *adjacent != Trace::None;
            }
        }

        (possible, incoming)
    }

    fn select_links(possible: [bool; 4], incoming: [bool; 4]) -> Option<[bool; 4]> {
        if incoming.iter().filter(|&&link| link).count() == 2 {
            Some(incoming)
        } else if possible.iter().filter(|&&link| link).count() == 2 {
            // Possible links also seed cells like corners without incoming paths.
            Some(possible)
        } else {
            None
        }
    }

    fn candidate_traces(&self, position: &Position) -> Vec<Trace> {
        let (possible, incoming) = self.neighbor_links(position);
        // only branch on spaces already reached by a placed pipe
        if !incoming.contains(&true) {
            return Vec::new();
        }

        [
            Trace::Vertical,
            Trace::Horizontal,
            Trace::AboveLeft,
            Trace::AboveRight,
            Trace::BelowLeft,
            Trace::BelowRight,
        ]
        .into_iter()
        .filter(|&trace| {
            let links = trace.links();
            (0..4).all(|ix| (!links[ix] || possible[ix]) && (!incoming[ix] || links[ix]))
        })
        .collect()
    }

    fn has_short_loop(&self, changed: &[(Position, Trace)], pipe_count: usize) -> bool {
        let mut visited = HashSet::new();

        // Only components touched by this trial can have just become closed.
        for &(start, _) in changed {
            if !self.entries[&start].is_pipe() || visited.contains(&start) {
                continue;
            }

            let mut stack = vec![start];
            let mut closed = true;
            let mut size = 0;

            while let Some(position) = stack.pop() {
                if !visited.insert(position) {
                    continue;
                }
                size += 1;

                for (ix, delta) in DIRECTIONS.iter().enumerate() {
                    if !self.entries[&position].links()[ix] {
                        continue;
                    }
                    let neighbor = Position {
                        r: position.r + delta.0,
                        c: position.c + delta.1,
                    };
                    match self.entries.get(&neighbor) {
                        Some(entry) if entry.is_pipe() && entry.links()[3 - ix] => {
                            stack.push(neighbor);
                        }
                        _ => closed = false,
                    }
                }
            }

            // once closed, this component cannot reach any other placed pipe.
            if closed && size < pipe_count {
                return true;
            }
        }

        false
    }

    fn total_cost(&self) -> i64 {
        self.entries
            .iter()
            .map(|(p, e)| (1 + p.r + p.c * 1_000) * e.cost())
            .sum()
    }
}

fn parse_from_file() -> MainBoard {
    let input = std::fs::read_to_string("input.txt").unwrap();
    parse_board(&input)
}

fn parse_board(input: &str) -> MainBoard {
    // setup for iteration
    let mut entries = HashMap::new();
    let mut cursor = Position { r: 0, c: 0 };

    for line in input.lines() {
        for char in line.chars() {
            let trace = match char {
                '|' => Trace::Vertical,
                '-' => Trace::Horizontal,
                'L' => Trace::AboveRight,
                'J' => Trace::AboveLeft,
                '7' => Trace::BelowLeft,
                'F' => Trace::BelowRight,
                '.' => Trace::None,
                _ => Trace::Obstruction,
            };

            // assemble an entry
            entries.insert(cursor, trace);

            // shift cursor
            cursor.c += 1;
        }

        // shift cursor
        cursor.r += 1;
        cursor.c = 0;
    }

    MainBoard { entries }
}

fn fill_easy(
    main_board: &mut MainBoard,
    positions: impl IntoIterator<Item = Position>,
) -> Vec<(Position, Trace)> {
    let mut pending: VecDeque<_> = positions.into_iter().collect();
    let mut changed = Vec::new();

    while let Some(position) = pending.pop_front() {
        if main_board.fill_in_trace(&position) {
            changed.push((position, main_board.entries[&position]));
            for (dr, dc) in DIRECTIONS {
                pending.push_back(Position {
                    r: position.r + dr,
                    c: position.c + dc,
                });
            }
        }
    }

    changed
}

fn first_iterative_fill(main_board: &mut MainBoard) {
    let positions = main_board.entries.keys().copied().collect::<Vec<_>>();
    fill_easy(main_board, positions);
}

fn second_iterative_fill(main_board: &mut MainBoard) {
    let positions = main_board.entries.keys().copied().collect::<Vec<_>>();
    let mut pipe_count = main_board
        .entries
        .values()
        .filter(|entry| entry.is_pipe())
        .count();

    loop {
        let mut changed = false;

        for position in &positions {
            if main_board.entries[position] != Trace::None {
                continue;
            }

            let mut valid = Vec::new();
            for trace in main_board.candidate_traces(position) {
                main_board.replace_trace(position, trace);
                let neighbors = DIRECTIONS.map(|(dr, dc)| Position {
                    r: position.r + dr,
                    c: position.c + dc,
                });
                let mut trial = vec![(*position, trace)];
                trial.extend(fill_easy(main_board, neighbors));
                let short_loop = main_board.has_short_loop(&trial, pipe_count + trial.len());

                for &(changed_position, _) in &trial {
                    *main_board.entries.get_mut(&changed_position).unwrap() = Trace::None;
                }
                if !short_loop {
                    valid.push(trial);
                }
            }

            if valid.len() == 1 {
                let trial = valid.pop().unwrap();
                pipe_count += trial.len();
                for (changed_position, trace) in trial {
                    main_board.replace_trace(&changed_position, trace);
                }
                changed = true;
                break;
            }
        }

        if !changed {
            break;
        }
    }
}

fn main() {
    // parse the input from file
    let mut main_board = parse_from_file();

    // first part
    first_iterative_fill(&mut main_board);
    println!("cost of basic repair: {}", main_board.total_cost());

    // second part
    second_iterative_fill(&mut main_board);
    println!("cost of total repair: {}", main_board.total_cost());
}
