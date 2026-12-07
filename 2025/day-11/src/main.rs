use std::collections::{HashMap, HashSet};

type DirectedAcyclicGraph = HashMap<String, Vec<String>>;

pub fn count_paths(graph: &DirectedAcyclicGraph, start: &str, end: &str) -> i64 {
    // check for early return
    if start == end {
        return 1;
    }

    // setup for iteration
    let mut stack = Vec::new();
    let mut order = Vec::new();
    let mut visited = HashSet::new();

    visited.insert(start);
    stack.push((start, 0usize));

    // iterate over the graph, DFS style
    while let Some((node, child)) = stack.last_mut() {
        let key = *node;
        let child_count = graph.get(key).map_or(0, Vec::len);

        // we need to traverse on children first
        if *child < child_count {
            // get the next child
            let Some(children) = graph.get(key) else {
                continue;
            };
            let next_child = children[*child].as_str();

            // either way, shift to the next child
            *child += 1;

            // extend search to the next child
            if visited.insert(next_child) {
                stack.push((next_child, 0));
            }
        } else {
            // visited all children
            order.push(*node);
            stack.pop();
        }
    }

    // setup for iteration
    let mut path_cache = HashMap::new();
    path_cache.insert(end, 1);

    // traverse the nodes in children -> parent order
    for &node in &order {
        if node == end {
            continue;
        }

        let mut local_total = 0;
        if let Some(children) = graph.get(node) {
            for child in children {
                local_total += path_cache.get(child.as_str()).copied().unwrap_or(0);
            }
        }

        path_cache.insert(node, local_total);
    }

    path_cache.get(start).copied().unwrap_or(0)
}

fn parse_from_file() -> DirectedAcyclicGraph {
    let mut graph = DirectedAcyclicGraph::new();

    let content = std::fs::read_to_string("input.txt").unwrap();
    for line in content.lines() {
        let (from_node, remainder) = line.split_once(':').unwrap();
        let to_nodes = remainder.split_whitespace();

        for to_node in to_nodes {
            graph
                .entry(from_node.to_string())
                .or_default()
                .push(to_node.to_string());
        }
    }

    graph
}

fn main() {
    // parse input from file
    let graph = parse_from_file();

    // first part
    let count = count_paths(&graph, "you", "out");
    println!("total # of paths between you & out: {count}");

    // second part
    let svr_to_dac = count_paths(&graph, "svr", "dac");
    let dac_to_fft = count_paths(&graph, "dac", "fft");
    let fft_to_out = count_paths(&graph, "fft", "out");

    let svr_to_fft = count_paths(&graph, "svr", "fft");
    let fft_to_dac = count_paths(&graph, "fft", "dac");
    let dac_to_out = count_paths(&graph, "dac", "out");

    let total = (svr_to_dac * dac_to_fft * fft_to_out) +
        (svr_to_fft * fft_to_dac * dac_to_out);
    println!("total # of paths between svr & out: {total}");
}
