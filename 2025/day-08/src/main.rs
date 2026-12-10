use std::collections::HashMap;

#[derive(Debug)]
struct Node {
    x: i64,
    y: i64,
    z: i64,
}

type Distance = (i64, usize, usize);

#[derive(Debug, Default)]
struct Circuits {
    entries: HashMap<usize, Vec<usize>>,
    lookup: HashMap<usize, usize>,
}

impl Circuits {
    fn get_free_ix(&self) -> usize {
        let mut ix = 1;

        while self.entries.contains_key(&ix) {
            ix += 1;
        }

        ix
    }

    fn merge_two_circuit(&mut self, first: usize, last: usize) {
        // re-map to smaller / larger
        let smaller = first.min(last);
        let larger = first.max(last);

        // move entries from larger circuit to smaller, change lookup
        let entries = self.entries.remove(&larger).unwrap_or_default();
        for &entry in &entries {
            let value = self.lookup.entry(entry).or_default();
            *value = smaller;
        }

        let target = self.entries.entry(smaller).or_default();
        target.extend(entries);
    }
}

fn parse_from_file() -> Vec<Node> {
    let input = std::fs::read_to_string("input.txt").unwrap();
    let mut nodes = Vec::new();

    for line in input.lines() {
        let parts: Vec<&str> = line.split(',').collect();

        match parts.as_slice() {
            [x, y, z] => {
                let x = x.parse().unwrap();
                let y = y.parse().unwrap();
                let z = z.parse().unwrap();

                let node = Node { x, y, z };
                nodes.push(node);
            }
            _ => {}
        }
    }

    nodes
}

fn get_sorted_distances(nodes: &[Node]) -> Vec<Distance> {
    let mut distances = Vec::new();

    // generate pairwise distances, as they are symmetrical
    for (i, from_node) in nodes.iter().enumerate() {
        for (j, to_node) in nodes.iter().enumerate().skip(i + 1) {
            // euclid's 3D distance, without the square root
            let delta_x = (from_node.x - to_node.x).pow(2);
            let delta_y = (from_node.y - to_node.y).pow(2);
            let delta_z = (from_node.z - to_node.z).pow(2);

            let distance = delta_x + delta_y + delta_z;
            distances.push((distance, i, j));
        }
    }

    // sort by distance, then by indices
    distances.sort_unstable();

    distances
}

fn process_next_connection(
    distances: &[Distance],
    circuits: &mut Circuits,
    cursor: usize,
) -> usize {
    let (_, from, to) = distances[cursor];

    // check if this connection is already made
    let from_circuit = circuits.lookup.get(&from).copied().unwrap_or(0);
    let to_circuit = circuits.lookup.get(&to).copied().unwrap_or(0);

    // separate cases
    if from_circuit == 0 && to_circuit == 0 {
        // entirely new circuit
        let new_circuit = circuits.get_free_ix();
        circuits.entries.insert(new_circuit, vec![from, to]);

        circuits.lookup.insert(from, new_circuit);
        circuits.lookup.insert(to, new_circuit);
    } else if from_circuit == 0 || to_circuit == 0 {
        // independent node to old circuit
        let old_circuit = from_circuit.max(to_circuit);
        if from_circuit == 0 {
            let entry = circuits.entries.entry(old_circuit).or_default();
            entry.push(from);

            circuits.lookup.insert(from, old_circuit);
        } else {
            let entry = circuits.entries.entry(old_circuit).or_default();
            entry.push(to);

            circuits.lookup.insert(to, old_circuit);
        }
    } else if from_circuit != to_circuit {
        // call the complicated merge logic
        circuits.merge_two_circuit(from_circuit, to_circuit);
    }

    cursor + 1
}

fn get_largest_three_circuits(distances: &[Distance], maximum_steps: usize) -> Vec<usize> {
    // temporary storages
    let mut circuits = Circuits::default();
    let mut cursor = 0;

    for _ in 0..maximum_steps {
        // call the process step
        cursor = process_next_connection(distances, &mut circuits, cursor);

        // safety stop, just in case
        if cursor >= distances.len() {
            break;
        }
    }

    // extract circuit sizes
    let mut sorted_circuits = circuits
        .entries
        .values()
        .map(Vec::len)
        .collect::<Vec<usize>>();
    sorted_circuits.sort_unstable();

    // extract three largest circuits
    sorted_circuits.reverse();
    sorted_circuits.truncate(3);

    sorted_circuits
}

fn find_final_connection(nodes: &[Node], distances: &[Distance]) -> (i64, i64) {
    // temporary storages
    let mut circuits = Circuits::default();
    let mut cursor = 0;

    while cursor < distances.len() {
        // call the process step
        cursor = process_next_connection(distances, &mut circuits, cursor);

        // check if everything is a circuit
        if circuits.lookup.len() == nodes.len() {
            cursor -= 1;
            break;
        }
    }

    // return two relevant nodes
    let final_distance = distances[cursor];
    let from_x = nodes[final_distance.1].x;
    let to_x = nodes[final_distance.2].x;

    (from_x, to_x)
}

fn main() {
    // parse the input file
    let nodes = parse_from_file();
    let distances = get_sorted_distances(&nodes);

    // first part
    let largest_three = get_largest_three_circuits(&distances, 1_000);
    let first_number = largest_three.iter().product::<usize>();
    println!("first magic number: {first_number}");

    // second part
    let final_connection = find_final_connection(&nodes, &distances);
    let second_number = final_connection.0 * final_connection.1;
    println!("second magic number: {second_number}");
}
