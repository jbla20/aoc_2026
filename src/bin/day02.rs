use std::cmp::Ordering;

/////////////
// HELPERS //
/////////////

const NUM_COLORS: usize = 6;

fn char_to_color(c: char) -> usize {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("invalid color {c:?}"),
    }
}

fn input_as_colors(input: &str, start_key: char) -> Vec<usize> {
    let mut colors: Vec<usize> = vec![char_to_color(start_key)];
    colors.extend(input.trim().chars().map(char_to_color));
    colors
}

fn compute_distance(colors: &[usize]) -> i64 {
    let mut sum = 0;
    for &[prev, curr] in colors.array_windows() {
        sum += match prev.cmp(&curr) {
            Ordering::Less => curr - prev,
            _ => NUM_COLORS + curr - prev,
        }
    }

    i64::try_from(sum).unwrap()
}

///////////
// PARTS //
///////////

fn part1(input: &str) -> i64 {
    let start_key = 'r';
    let colors = input_as_colors(input, start_key);

    compute_distance(&colors)
}

fn part2(input: &str) -> i64 {
    let start_key = 'r';
    let colors = input_as_colors(input, start_key);

    let mut color_arr: [usize; NUM_COLORS] = [0; NUM_COLORS];
    for &c in &colors {
        color_arr[c] += 1;
    }

    // Keep each color together (same-color neighbours score a full 6) and visit the
    // colors backwards around the wheel from red, so each change of color scores as
    // much as possible
    let mut key = char_to_color(start_key);
    let mut colors_reordered: Vec<usize> = Vec::new();
    for _ in 0..NUM_COLORS {
        colors_reordered.extend(std::iter::repeat_n(key, color_arr[key]));
        if key == 0 {
            key = NUM_COLORS - 1;
        } else {
            key -= 1;
        }
    }

    compute_distance(&colors_reordered)
}

fn main() {
    aoc2026::run(2, part1, part2);
}

///////////
// TESTS //
///////////

#[cfg(test)]
mod tests {
    use super::*;

    // Paste the example from the puzzle between the quotes, without indenting it.
    // The backslash after the opening quote skips the first newline.
    const EXAMPLE1_1: &str = "roygbv";
    const EXAMPLE1_2: &str = "vbgyor";
    const EXAMPLE1_3: &str = "vvvvvv";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE1_1), 11);
        assert_eq!(part1(EXAMPLE1_2), 30);
        assert_eq!(part1(EXAMPLE1_3), 35);
    }

    const EXAMPLE2_1: &str = "vrvbvg";
    const EXAMPLE2_2: &str = "groovyyoyo";
    const EXAMPLE2_3: &str = "roygbvroygbvroygbv";

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE2_1), 33);
        assert_eq!(part2(EXAMPLE2_2), 55);
        assert_eq!(part2(EXAMPLE2_3), 103);
    }
}
