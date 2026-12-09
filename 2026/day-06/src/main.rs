use std::collections::{HashMap, HashSet, VecDeque, hash_map::Entry::Vacant};

const FIRST_TARGET: (i64, i64) = (47, 30);
const SECOND_TARGET: (i64, i64) = (29, 59);
const THIRD_TARGET: (i64, i64) = (56, 35);
const TARGET_ID: i64 = 2026;

#[derive(Debug, Default)]
struct Lights {
    connections: HashMap<i64, HashSet<i64>>,
    dimensions: (i64, i64),
    places: HashMap<i64, (i64, i64)>,
}

impl Lights {
    fn find_a_corner(&self) -> i64 {
        for (&node, neighbors) in &self.connections {
            if neighbors.len() == 2 {
                return node;
            }
        }

        0
    }

    fn number_one_row(&mut self, nodes: &[i64]) {
        for (ix, &node) in nodes.iter().enumerate() {
            let column = i64::try_from(ix).unwrap_or_default();
            self.places.insert(node, (0, column));
        }
    }

    fn find_center_light(&self) -> i64 {
        let target = (self.dimensions.0 / 2, self.dimensions.1 / 2);

        for (id, place) in &self.places {
            if *place == target {
                return *id;
            }
        }

        0
    }

    fn transform_place(
        &self,
        original: (i64, i64),
        rotation: u8,
        flipped: bool,
    ) -> (i64, i64) {
        let mut dimensions = self.dimensions;
        let mut place = original;

        if flipped {
            place.1 = dimensions.1 - place.1;
        }

        for _ in 0..rotation {
            place = (place.1, dimensions.0 - place.0);
            dimensions = (dimensions.1, dimensions.0);
        }

        place
    }
}

fn parse_from_file() -> Lights {
    let input = std::fs::read_to_string("input.txt").unwrap();
    let mut lights = Lights::default();

    for line in input.lines() {
        let (first, remainder) = line.split_once('-').unwrap_or_default();
        let from_id = first.parse::<i64>().unwrap();

        let blocks = remainder.split(',');
        for block in blocks {
            let to_id = block.parse::<i64>().unwrap();

            // add edges to both
            lights.connections.entry(from_id).or_default().insert(to_id);
            lights.connections.entry(to_id).or_default().insert(from_id);
        }
    }

    lights
}

fn find_shortest_row(lights: &mut Lights) -> Vec<i64> {
    let mut visited = HashSet::new();
    let mut queue = VecDeque::new();

    // setup for iteration
    let start_node = lights.find_a_corner();
    let start_nodes = vec![start_node];
    queue.push_back((start_node, start_nodes));

    while let Some((node, nodes)) = queue.pop_front() {
        // filter out already visited nodes
        if visited.contains(&node) {
            continue;
        }

        visited.insert(node);

        if let Some(connections) = lights.connections.get(&node) {
            // check if we reached the closest corner
            if node != start_node && connections.len() == 2 {
                lights.number_one_row(&nodes);
                return nodes;
            }

            // queue nodes along the connection
            for &next_node in connections {
                let mut next_nodes = nodes.clone();
                next_nodes.push(next_node);

                queue.push_back((next_node, next_nodes));
            }
        }
    }

    Vec::new()
}

fn number_all_lights(lights: &mut Lights) {
    // number the first row, in whatever orientation
    let mut nodes = find_shortest_row(lights);

    while !nodes.is_empty() {
        let mut next_nodes = Vec::new();

        // check each node for unnumbered neighbours
        for node in nodes {
            // extend dimensions
            let Some(&place) = lights.places.get(&node) else {
                continue;
            };

            lights.dimensions = lights.dimensions.max(place);

            // queue nodes along the connection
            let Some(connections) = lights.connections.get(&node) else {
                continue;
            };

            for &next_node in connections {
                if let Vacant(next_place) = lights.places.entry(next_node) {
                    next_place.insert((place.0 + 1, place.1));
                    next_nodes.push(next_node);
                }
            }
        }

        // switch to the next row
        nodes = next_nodes;
    }
}

fn shimmy_places(lights: &Lights) -> (i64, i64) {
    let &first_original = lights.places.get(&1).unwrap();
    let &second_original = lights.places.get(&2).unwrap();
    let &third_original = lights.places.get(&3).unwrap();

    for rotation in 0..4 {
        for flipped in [false, true] {
            let first = lights.transform_place(first_original, rotation, flipped);
            let delta = (FIRST_TARGET.0 - first.0, FIRST_TARGET.1 - first.1);

            let second = lights.transform_place(second_original, rotation, flipped);
            let third = lights.transform_place(third_original, rotation, flipped);

            if (second.0 + delta.0, second.1 + delta.1) == SECOND_TARGET
                && (third.0 + delta.0, third.1 + delta.1) == THIRD_TARGET
            {
                // generate the target's final place
                let &target_original = lights.places.get(&TARGET_ID).unwrap();
                let target = lights.transform_place(target_original, rotation, flipped);
                return (target.0 + delta.0, target.1 + delta.1);
            }
        }
    }

    (0, 0)
}

fn main() {
    // parse from input file
    let mut lights = parse_from_file();
    number_all_lights(&mut lights);

    // first part
    let center_light = lights.find_center_light();
    println!("id of the light in the center of the grid: {center_light}");

    // second part
    let target_place = shimmy_places(&lights);
    println!("place of the light with the target id: {},{}", target_place.0, target_place.1);
}
