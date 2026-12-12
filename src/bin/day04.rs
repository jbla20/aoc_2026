use std::collections::HashMap;
use std::collections::HashSet;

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

    // Smallest possible pattern length is the number of unique characters
    let mut pattern_length = unique_chars.len();

    // Test pattern lengths until we find a valid one
    for i in pattern_length..=line.len() {
        if is_valid_pattern(&unique_chars, i) {
            pattern_length = i;
            break;
        }
    }
    
    pattern_length
}

fn is_valid_pattern(unique_chars: &HashMap<char, Vec<usize>>, pattern_length: usize) -> bool {
    let mut remainder_set: HashSet<usize> = HashSet::new();

    for indices in unique_chars.values() {
        // Collect the indices into a group of remainders modulo the pattern length
        let group = indices.iter().map(|&index| index % pattern_length).collect();

        // Check if any of the remainders in this group are already in the remainder set
        if !remainder_set.is_disjoint(&group) {
            return false;
        }

        // Extend the remainder set with the new group of remainders
        remainder_set.extend(group);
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
