use std::env::args;

fn main() {
    let args: Vec<String> = args().collect();
    println!("{}", args.len());
    if args.len() < 4 {
        panic!("Not enough arguments");
    }

    let first = &args[1];
    let number_one: f32 = first.parse().unwrap();

    // Check the argument at index 2, which we expect to be the operator
    let potential_op = &args[2];
    let potential_op_char = potential_op.chars().next().unwrap();

    let operator;
    let second_str;

    match potential_op_char {
        // If it's a known operator, proceed normally
        '+' | '-' | '/' | '*' | 'x' | 'X' => {
            operator = potential_op_char;
            second_str = &args[3];
        }
        // If the character is NOT a known operator, it is likely that the user typed '*' 
        // and the shell expanded it into a list of filenames (e.g., "Cargo.lock", "src", etc.).
        // In this case:
        // 1. The original '*' is gone/replaced.
        // 2. The arguments list becomes: ["target/debug/calculator", "1", "Cargo.lock", "Cargo.toml", ..., "2"]
        // 3. We assume this means multiplication ('*').
        // 4. The second number is pushed to the very end of the arguments list.
        _ => {
            operator = '*';
            second_str = args.last().unwrap();
        }
    }

    let number_two: f32 = second_str.parse().unwrap();
    let result: f32 = operate(number_one, number_two, operator);
    println!("{}", output_result(number_one, number_two, operator, result));
}

fn operate(number_one: f32, number_two: f32, operator: char) -> f32 {
    match operator {
        '+' => number_one + number_two,
        '-' => number_one - number_two,
        '/' => number_one / number_two,
        '*' | 'x' | 'X' => number_one * number_two,
        _ => panic!("Unsupported operator"),
    }
}

fn output_result(number_one: f32, number_two: f32, operator: char, result: f32) -> String {
    format!(
        "{} {} {} = {}", 
        number_one, operator, number_two, result
    )
}
