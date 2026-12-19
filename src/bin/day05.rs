use std::collections::HashSet;

/////////////
// HELPERS //
/////////////


fn parse_input(input: &str) -> Vec<&str> {
    input.split_whitespace().collect()
}

fn apply_operation(value: i64, raw_operation: &str) -> i64 {
    // Remove leading and trailing square brackets
    let operation_trimmed = raw_operation.trim_start_matches('[').trim_end_matches(']');
    
    // Extract all digit characters from the operation string and convert them to i64 values
    let operation_values: Vec<i64> = operation_trimmed
        .chars()
        .filter_map(|c| c.to_digit(10))
        .map(i64::from)
        .collect();

    
    if operation_trimmed.chars().all(|c| c.is_ascii_digit()) {
        return operation_1(value, &operation_values);
    }
    if operation_trimmed.contains('*') {
        return operation_2(value, &operation_values);
    }
    if operation_trimmed.contains('/') {
        return operation_3(value, &operation_values);
    }
    if operation_trimmed.contains("->") {
        return operation_4(value, &operation_values);
    }
    if operation_trimmed.contains("oct") {
        return operation_5(value, &operation_values);
    }
    if operation_trimmed.contains("bksp") {
        return operation_6(value, &operation_values);
    }
    panic!("Unknown operation");
}

// Append operation: adds the operation_value to the value
fn operation_1(value: i64, operation_values: &[i64]) -> i64 {
    assert!(operation_values.len() == 1);

    let mut value_str = value.to_string();
    let operation_value_str = operation_values[0].to_string();
    value_str.push_str(&operation_value_str);

    value_str.parse::<i64>().unwrap_or(value)
}

// Multiplication operation: multiplies the value by the operation_value
fn operation_2(value: i64, operation_values: &[i64]) -> i64 {
    assert!(operation_values.len() == 1);

    value * operation_values[0]
}

// Division operation: divides the value by the operation_value
fn operation_3(value: i64, operation_values: &[i64]) -> i64 {
    assert!(operation_values.len() == 1);

    value / operation_values[0]
}

// Replace operation: replaces all digits matching the first operation_value with the second operation_value
fn operation_4(value: i64, operation_values: &[i64]) -> i64 {
    assert!(operation_values.len() == 2);

    let value_str = value.to_string();
    let from_digit_str = operation_values[0].to_string();
    let to_digit_str = operation_values[1].to_string();
    let result_str = value_str.replace(&from_digit_str, &to_digit_str);

    result_str.parse::<i64>().unwrap_or(value)
}

// Octal operation: Changes the value to an octal number
fn operation_5(value: i64, operation_values: &[i64]) -> i64 {
    assert!(operation_values.is_empty());
    
    let octal_str = format!("{:o}", value);

    octal_str.parse::<i64>().unwrap_or(value)
}

// Backspace operation: removes the last digit from the value
fn operation_6(value: i64, operation_values: &[i64]) -> i64 {
    assert!(operation_values.is_empty());

    let mut value_str = value.to_string();
    value_str.pop();

    value_str.parse::<i64>().unwrap_or(value)
}

fn get_reached_values(initial_value: i64, max_presses: usize, max_value: i64, operations: &[&str]) -> HashSet<i64> {
    let mut level_values: Vec<Vec<i64>> = vec![vec![initial_value]; 1];
    let mut reached_values = HashSet::from([initial_value]);

    // Build the levels of reachable values for each number of presses
    let mut level_index = 0;
    while !level_values[level_index].is_empty() && level_index < max_presses {
        let mut next_level: Vec<i64> = Vec::new();
        for &level_value in &level_values[level_index] {
            for operation in operations {
                let new_value = apply_operation(level_value, operation);
                if new_value <= max_value && reached_values.insert(new_value) {
                    next_level.push(new_value);
                    if cfg!(debug_assertions) {
                        println!("New value: {new_value}");
                    }
                }
            }
        }

        level_values.push(next_level);
        level_index += 1;
    }
    reached_values
}

///////////
// PARTS //
///////////

// Combinatorial options:
// Combinations: x.iter().combinations(k)
// Combinations with replacement: x.iter().combinations_with_replacement(k)
// Permutations: x.iter().permutations(k)
// Permutations with replacement: std::iter::repeat_n(x.iter().copied(), k).multi_cartesian_product()

fn part1(input: &str) -> i64 {
    const INITIAL_VALUE: i64 = 0;
    const MAX_PRESSES: usize = 3;
    const MAX_VALUE: i64 = i64::MAX;
    
    let operations = parse_input(input);

    let reached_values = get_reached_values(INITIAL_VALUE, MAX_PRESSES, MAX_VALUE, &operations);
    reached_values.iter().sum()
}

fn part2(input: &str) -> i64 {
    const INITIAL_VALUE: i64 = 0;
    const MAX_PRESSES: usize = usize::MAX;
    const MAX_VALUE: i64 = 9999;
    
    let operations = parse_input(input);

    let reached_values = get_reached_values(INITIAL_VALUE, MAX_PRESSES, MAX_VALUE, &operations);
    reached_values.iter().sum()
}

fn main() {
    aoc2026::run(5, part1, part2);
}


///////////
// TESTS //
///////////

#[cfg(test)]
mod tests {
    use super::*;

    // Paste the example from the puzzle between the quotes, without indenting it.
    // The backslash after the opening quote skips the first newline.
    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 4268);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 35332647);
    }
}
