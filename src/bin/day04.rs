use std::collections::HashMap;

/////////////
// HELPERS //
/////////////

fn parse_input(input: &str) -> Vec<Vec<char>> {
    input.lines().map(|line| line.trim().chars().collect()).collect()
}

fn get_line_pattern_length(line: &[char]) -> usize {
    let unique_chars = get_unique_chars_map(line);
    if unique_chars.is_empty() {
        return 1;
    }

    // Find the first valid pattern length starting from the number of unique characters
    (unique_chars.len()..=line.len())
        .find(|&i| is_valid_pattern(&unique_chars, i))
        .expect("p = line.len() should always be valid")
}

fn is_valid_pattern(unique_chars: &HashMap<char, Vec<usize>>, pattern_length: usize) -> bool {
    let mut occupied_remainders = vec![false; pattern_length];

    for indices in unique_chars.values() {
        // Check if any of the indeces match an already occupied remainder
        if indices.iter().any(|&index| occupied_remainders[index % pattern_length]) {
            return false;
        }

        // Extend the occupied remainders
        for &index in indices {
            occupied_remainders[index % pattern_length] = true;
        }
    }

    true
}

fn get_unique_chars_map(line: &[char]) -> HashMap<char, Vec<usize>> {
    let mut result = HashMap::new();
    for (i, &c) in line.iter().enumerate() {
        if c != '?' {
            result.entry(c).or_insert(Vec::new()).push(i);
        }
    }
    result
}

///////////
// PARTS //
///////////

fn part1(input: &str) -> i64 {
    let lines = parse_input(input);

    // Sum the pattern lengths for all lines
    lines.iter().map(|line| get_line_pattern_length(line) as i64).sum()
}

fn part2(input: &str) -> i64 {
    let lines = parse_input(input);

    // Combine all the lines into a single sequence of characters and get its pattern length
    let combined: Vec<char> = lines.iter().flat_map(|line| line.iter()).cloned().collect();
    get_line_pattern_length(&combined) as i64
}

fn main() {
    aoc2026::run(4, part1, part2);
}


///////////
// TESTS //
///////////

#[cfg(test)]
mod tests {
    use super::*;

    // Paste the example from the puzzle between the quotes, without indenting it.
    // The backslash after the opening quote skips the first newline.
    const EXAMPLE_1: &str = "\
    rgbrgbrgbr
    ?rv
    o??v???y
    ??bg?v??
    ??b?????
    ???";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE_1), 3 + 2 + 5 + 4 + 1 + 1);
    }

    const EXAMPLE_2: &str = "\
    rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r";

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE_2), 16);
    }
}
