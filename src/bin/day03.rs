/////////////
// HELPERS //
/////////////

fn input_as_map(input: &str) -> Vec<Vec<bool>> {
    input.lines().map(|line| {
        line.trim().chars().map(|c| c == '#').collect()
    }).collect()
}

fn is_set(map: &[Vec<bool>], y: i64, x: i64) -> bool {
    if y < 0 || x < 0 {
        return false;
    }

    let y = y as usize;
    let x = x as usize;

    map.get(y).and_then(|row| row.get(x)).copied().unwrap_or(false)
}

fn is_rotated_square(map: &[Vec<bool>], y: i64, x: i64, dy: i64, dx: i64) -> bool {
    let mut new_y = y;
    let mut new_x = x;
    let mut temp_dy = dy;
    let mut temp_dx = dx;

    for _ in 0..3 {
        new_y += temp_dy;
        new_x += temp_dx;

        // Check if the new position is valid
        if !is_set(map, new_y, new_x) {
            return false;
        }

        // Rotate the vector 90 degrees ccw
        (temp_dy, temp_dx) = (-temp_dx, temp_dy);
    }

    true
}

fn count_squares(map: &[Vec<bool>], allowed: impl Fn(i64, i64) -> bool) -> i64 {
    let height = map.len() as i64;
    let width = map[0].len() as i64;
    let mut count = 0;
    for y in 0..height {
        for x in 0..width {
            if !is_set(map, y, x) {
                continue;
            }
            
            // Go through all possible vectors (dy, dx) starting from (y, x). We only iterate over one half-open quadrant to ensure that the vector from 
            // each corner always lands in a new quadrant so we only count each square once.
            for dy in 0..height - y {
                for dx in 1..width - x {
                    if !allowed(dy, dx) {
                        continue;
                    }

                    // Check if a new rotated square can be formed starting at (y, x) with vector (dy, dx)
                    if is_rotated_square(map, y, x, dy, dx) {
                        count += 1;
                    }
                }
            }
        }
    }
    count
}

///////////
// PARTS //
///////////

fn part1(input: &str) -> i64 {
    let map = input_as_map(input);

    // Only allow horizontal vectors (dy == 0)
    count_squares(&map, |dy, _| dy == 0)
}

fn part2(input: &str) -> i64 {
    let map = input_as_map(input);

    // Allow all vectors
    count_squares(&map, |_, _| true)
}

fn main() {
    aoc2026::run(3, part1, part2);
}


///////////
// TESTS //
///////////

#[cfg(test)]
mod tests {
    use super::*;

    // Paste the example from the puzzle between the quotes, without indenting it.
    // The backslash after the opening quote skips the first newline.
    const EXAMPLE1_1: &str = "\
    #.###
    .##.#
    ##.##
    .#.#.
    .##.#";

    const EXAMPLE1_2: &str = "\
    .##..
    .##.#
    .....
    #.##.
    ..##.";

    const EXAMPLE1_3: &str = "\
    #.#.#
    .....
    #.#.#
    .....
    #.#.#";

    const EXAMPLE1_4: &str = "\
    #####
    #####
    #####
    #####
    #####";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE1_1), 1);
        assert_eq!(part1(EXAMPLE1_2), 2);
        assert_eq!(part1(EXAMPLE1_3), 5);
        assert_eq!(part1(EXAMPLE1_4), 30);
    }

    const EXAMPLE2_1: &str = "\
    ....#..
    .......
    #......
    .......
    ......#
    .......
    ..#....";

    const EXAMPLE2_2: &str = "\
    #..#..#
    .......
    .......
    #..#..#
    .......
    .......
    #..#..#";

    const EXAMPLE2_3: &str = "\
    #.###
    .##.#
    ##.##
    .#.#.
    .##.#";

    const EXAMPLE2_4: &str = "\
    #######
    #######
    #######
    #######
    #######
    #######
    #######";

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE2_1), 1);
        assert_eq!(part2(EXAMPLE2_2), 6);
        assert_eq!(part2(EXAMPLE2_3), 5);
        assert_eq!(part2(EXAMPLE2_4), 196);
    }
}
