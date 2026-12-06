use std::collections::{HashMap, HashSet};

#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug, Default)]
struct Position {
    r: i64,
    c: i64,
}

#[derive(Debug, Default)]
struct Manifold {
    // chamber arrengement
    start: Position,
    splitters: HashSet<Position>,
    // chamber dimensions
    height: i64,
    width: i64,
}

type BeamTimeline = HashMap<Position, i64>;

impl Manifold {
    fn split_beams(&self, beams: &BeamTimeline) -> (BeamTimeline, i64) {
        let mut future = BeamTimeline::new();
        let mut hits = 0;

        // iterate over the beams present
        for (cursor, time) in beams {
            // check for splitter logic
            if self.splitters.contains(cursor) {
                // beam splits left & right, presume no doubled splitters
                let left = Position {
                    r: cursor.r + 1,
                    c: cursor.c - 1,
                };

                let left_time = future.entry(left).or_default();
                *left_time += time;

                let right = Position {
                    r: cursor.r + 1,
                    c: cursor.c + 1,
                };

                let right_time = future.entry(right).or_default();
                *right_time += time;

                // mark as a hit
                hits += 1;
            } else {
                // beam continues downwards
                let position = Position {
                    r: cursor.r + 1,
                    c: cursor.c,
                };

                let position_time = future.entry(position).or_default();
                *position_time += time;
            }
        }

        (future, hits)
    }

    pub fn analyze_manifold(&self) -> (i64, BeamTimeline) {
        // setup initial beam state
        let mut beams = BeamTimeline::new();
        beams.insert(self.start, 1);

        // setup for iteration
        let mut total_hits = 0;
        let mut row = self.start.r;

        while row < self.height {
            let (future_beams, hits) = self.split_beams(&beams);
            total_hits += hits;

            // shift beams downward
            beams = future_beams;
            row += 1;
        }

        (total_hits, beams)
    }
}

fn parse_from_file() -> Manifold {
    let input = std::fs::read_to_string("input.txt").unwrap();

    // setup for iteration
    let mut manifold = Manifold::default();

    let mut r = 0;
    for line in input.lines() {
        let mut c = 0;

        for cell in line.chars() {
            match cell {
                'S' => manifold.start = Position { r, c },
                '^' => {
                    let position = Position { r, c };
                    manifold.splitters.insert(position);
                }
                _ => {}
            }

            // shift cursor
            c += 1;

            // adjust width
            manifold.width = c.max(manifold.width);
        }

        // shift cursor
        r += 1;

        // adjust height
        manifold.height = r.max(manifold.height);
    }

    manifold
}

fn main() {
    // parse input file
    let manifold = parse_from_file();

    // first & second part
    let (hits, final_beams) = manifold.analyze_manifold();
    println!("# of tachyon splitters hit: {hits}");

    let timelines = final_beams.into_values().sum::<i64>();
    println!("# of all possible timelines: {timelines}");
}
