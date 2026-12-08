use std::cmp::Reverse;
use std::collections::HashMap;

/////////////
// HELPERS //
/////////////

fn get_counts_as_vec(input: &str) -> Vec<(u32, usize)> {
    let mut counts: HashMap<u32, usize> = HashMap::new();
    for line in input.lines() {
        let value: u32 = line.trim().parse::<u32>().unwrap();
        *counts.entry(value).or_insert(0) += 1;
    }
    counts.into_iter().collect()
}

fn product_of_first_n(pairs: &[(u32, usize)], n: usize) -> i64 {
    pairs
        .iter()
        .take(n)
        .map(|&(value, _count)| i64::from(value))
        .product()
}

///////////
// PARTS //
///////////

fn part1(input: &str) -> i64 {
    // Construct a frequency map of the input values
    let mut counts = get_counts_as_vec(input);

    // Convert the frequency map into a sorted vector of (value, count) pairs, sorted by count in descending order
    counts.sort_by_key(|&(value, count)| (Reverse(count), value));

    // Take the first 3 elements (the most frequent values) from the sorted vector and return their product
    product_of_first_n(&counts, 3)
}

fn part2(input: &str) -> i64 {
    // Construct a frequency map of the input values
    let mut counts = get_counts_as_vec(input);

    // Convert the frequency map into a sorted vector of (value, count) pairs, sorted by count in ascending order
    counts.sort_by_key(|&(value, count)| (count, value));

    // Take the first 3 elements (the least frequent values) from the sorted vector and return their product
    product_of_first_n(&counts, 3)
}

fn main() {
    aoc2026::run(1, part1, part2);
}

///////////
// TESTS //
///////////

#[cfg(test)]
mod tests {
    use super::*;

    // Paste the example from the puzzle between the quotes, without indenting it.
    // The backslash after the opening quote skips the first newline.
    const EXAMPLE: &str = "\
    57
    57
    55
    57
    76
    78
    57
    45
    43
    78
    43
    76
    43
    78
    57
    45
    57
    76
    43
    43
    76";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 186276);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 193050);
    }
}
