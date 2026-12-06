#[derive(Debug, Default)]
enum Operator {
    #[default]
    None,
    Add,
    Multiply,
}

#[derive(Debug, Default)]
struct Line {
    numbers: Vec<i64>,
    operator: Operator,
}

#[derive(Debug, Default)]
struct Problem {
    lines: Vec<Line>,
}

fn read_input_buffer() -> String {
    std::fs::read_to_string("input.txt").unwrap()
}

fn parse_from_file_first(input: &str) -> Problem {
    let lines = input.lines().collect::<Vec<_>>();
    let (operator_line, number_lines) = lines.split_last().unwrap();

    // pre-process operator line
    let operators = operator_line.split_whitespace().collect::<Vec<_>>();
    let count = operators.len();

    // setup for iteration
    let mut lines: Vec<Line> = Vec::new();
    lines.resize_with(count, Default::default);

    for number_line in number_lines {
        // split number line
        let numbers = number_line.split_whitespace().collect::<Vec<_>>();

        for (i, value) in numbers.iter().enumerate() {
            let number = value.parse::<i64>().unwrap();
            lines[i].numbers.push(number);
        }
    }

    for (i, &operator) in operators.iter().enumerate() {
        lines[i].operator = match operator {
            "+" => Operator::Add,
            "*" => Operator::Multiply,
            _ => Operator::None,
        };
    }

    Problem { lines }
}

fn parse_from_file_second(input: &str) -> Problem {
    let rows: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();
    let width = rows.iter().map(Vec::len).max().unwrap_or(0);

    // setup for iteration
    let mut lines = Vec::new();
    let mut line = Line::default();

    // parse horizontally by index
    for column_ix in 0..width {
        let column: String = rows
            .iter()
            .filter_map(|row| row.get(column_ix).copied())
            .collect();

        // normalize the column
        let mut field = column.trim();

        // handle the empty columns
        if field.is_empty() {
            lines.push(line);

            // go to the next line
            line = Line::default();
            continue;
        }

        // check for operator
        let last = field.chars().last().unwrap_or_default();
        field = match last {
            '+' => {
                line.operator = Operator::Add;
                field[..field.len() - 1].trim()
            }
            '*' => {
                line.operator = Operator::Multiply;
                field[..field.len() - 1].trim()
            }
            _ => field,
        };

        // parse the field
        if let Ok(value) = field.parse::<i64>() {
            line.numbers.push(value);
        }
    }

    // add the last line at the edge
    if !line.numbers.is_empty() {
        lines.push(line);
    }

    Problem { lines }
}

fn do_cephalopod_math(problem: &Problem) -> i64 {
    let mut total = 0;

    for line in &problem.lines {
        let mut accumulator = *line.numbers.first().unwrap();

        for &operand in &line.numbers[1..] {
            match line.operator {
                Operator::Add => accumulator += operand,
                Operator::Multiply => accumulator *= operand,
                Operator::None => {}
            }
        }

        total += accumulator;
    }

    total
}

fn main() {
    // parse input file
    let input_buffer = read_input_buffer();
    let problem_first = parse_from_file_first(&input_buffer);

    // first part
    let first_total = do_cephalopod_math(&problem_first);
    println!("the grand total is: {first_total}");

    // parse input file, again
    let problem_second = parse_from_file_second(&input_buffer);

    // second part
    let second_total = do_cephalopod_math(&problem_second);
    println!("the grand total is: {second_total}");
}
