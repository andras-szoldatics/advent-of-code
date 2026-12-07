use std::collections::HashMap;

#[derive(Debug)]
struct Present {
    id: usize,
    exact_count: i64,
    approximate: i64,
    // TODO: exact shape
}

#[derive(Debug)]
struct Region {
    shape: (i64, i64),
    presents: Vec<usize>,
}

#[derive(Debug)]
struct Problem {
    presents: HashMap<usize, Present>,
    regions: Vec<Region>,
}

fn parse_present(block: &str) -> Option<Present> {
    let mut lines = block.lines();

    let first = lines.next()?;
    let id = first.split(':').next()?.parse::<usize>().ok()?;

    let mut exact_count = 0;
    let mut approximate = 0;
    for line in lines {
        for c in line.chars() {
            if c == '#' {
                exact_count += 1;
                approximate += 1;
            } else if c == '.' {
                approximate += 1;
            }
        }
    }

    Some(Present {
        id,
        exact_count,
        approximate,
    })
}

fn parse_region(line: &str) -> Option<Region> {
    let parts: Vec<_> = line.split_whitespace().collect();

    // setup for iteration
    let mut region = Region {
        shape: (0, 0),
        presents: Vec::new(),
    };

    for (i, part) in parts.iter().enumerate() {
        if i == 0 {
            // 4x4:
            let mut tmp = part.split(|c: char| !c.is_ascii_digit());
            let row = tmp.next().unwrap().parse::<i64>().ok()?;
            let column = tmp.next().unwrap().parse::<i64>().ok()?;
            region.shape = (row, column);
        } else {
            // 0 0 0 0 2 0
            let id = part.parse::<usize>().ok()?;
            region.presents.push(id);
        }
    }

    Some(region)
}

fn parse_regions(lines: &str) -> Vec<Region> {
    lines.lines().filter_map(parse_region).collect::<Vec<_>>()
}

fn parse_from_file() -> Problem {
    let input = std::fs::read_to_string("input.txt").unwrap();
    let blocks = input.split("\n\n").collect::<Vec<_>>();

    let (region_block, present_blocks) = blocks.split_last().unwrap();

    let regions = parse_regions(region_block);
    let presents = present_blocks
        .iter()
        .filter_map(|l| parse_present(l))
        .map(|p| (p.id, p))
        .collect::<HashMap<_, _>>();

    Problem { presents, regions }
}

#[derive(Debug, Default)]
struct Class {
    impossible: usize,
    pretty_hard: usize,
    trivial: usize,
}

fn classify_problem(problem: &Problem) -> Class {
    let mut class = Class::default();

    // iterate over regions
    for region in &problem.regions {
        let space = region.shape.0 * region.shape.1;

        // setup for iteration
        let mut upper = 0;
        let mut lower = 0;

        for (ix, c) in region.presents.iter().enumerate() {
            let Some(present) = problem.presents.get(&ix) else {
                continue;
            };

            let count = i64::try_from(*c).unwrap();
            upper += present.approximate * count;
            lower += present.exact_count * count;
        }

        if upper <= space {
            class.trivial += 1;
        } else if lower > space {
            class.impossible += 1;
        } else {
            class.pretty_hard += 1;
        }
    }

    class
}

fn main() {
    // parse input file
    let problem = parse_from_file();

    // first and only part
    let class = classify_problem(&problem);
    if class.pretty_hard != 0 {
        println!("the real input has no such entries, and shouldn't have (?)");
        println!("{class:#?}");
    } else {
        println!("# of regions that can fit the presents: {}", class.trivial);
        println!("{class:#?}");
    }
}
