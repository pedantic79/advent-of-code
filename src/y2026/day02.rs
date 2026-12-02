use aoc_harness::{aoc, aoc_generator};

/// Maps each waypoint letter to its place in the repeating `roygbv` pattern.
fn color_index(letter: u8) -> usize {
    match letter {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => panic!("unknown color {:?}", letter as char),
    }
}

#[aoc_generator(day2)]
pub fn generator(input: &[u8]) -> Vec<usize> {
    input.iter().map(|&letter| color_index(letter)).collect()
}

/// Distance from waypoint color `from` to the next `to` strictly ahead: 1..=6.
fn distance(from: usize, to: usize) -> usize {
    (to + 5 - from) % 6 + 1
}

#[aoc(day2, part1)]
pub fn part1(program: &[usize]) -> usize {
    let mut position = 0; // Start at red.
    let mut total = 0;
    for &color in program {
        total += distance(position, color);
        position = color;
    }
    total
}

#[aoc(day2, part2)]
pub fn part2(program: &[usize]) -> usize {
    // The last color is the lowest non-red one present (None if only red).
    let last_color = (1..6).find(|color| program.contains(color));

    // When we repeat the same color, we get the maximum distance of 6.
    // Then we move to the furthest color remaining, which is at most 5.
    // This means we only lose distance moving from one color to the next.
    // The total amount lost is the same as the distance from last_color to red.
    // So, 6 * program.len() - (6 - last_color)
    //
    // e.g., rybryb has no o but has y, so 6 * 6 - (6 - 2) = 32.
    6 * program.len() - last_color.map_or(0, |color| 6 - color)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_test() {
        for (program, expected) in [
            ("obbvb", 16),
            ("roygbv", 11),
            ("vbgyor", 30),
            ("vvvvvv", 35),
        ] {
            assert_eq!(part1(&generator(program.as_bytes())), expected, "{program}");
        }
    }

    #[test]
    fn part2_test() {
        for (program, expected) in [
            ("rybryb", 32),
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ] {
            assert_eq!(part2(&generator(program.as_bytes())), expected, "{program}");
        }
    }

    /// Plays the greedy rule one move at a time, as the puzzle describes it.
    fn part2_simulated(program: &[usize]) -> usize {
        let mut counts = [0; 6];
        for &color in program {
            counts[color] += 1;
        }
        let mut position = 0;
        let mut total = 0;
        for _ in program {
            let next = (0..6)
                .map(|back| (position + 6 - back) % 6)
                .find(|&color| counts[color] > 0)
                .unwrap();
            counts[next] -= 1;
            total += distance(position, next);
            position = next;
        }
        total
    }

    #[test]
    fn part2_matches_simulation_for_all_short_programs() {
        let mut program = Vec::new();
        for len in 0..=6u32 {
            for mut code in 0..6usize.pow(len) {
                program.clear();
                for _ in 0..len {
                    program.push(code % 6);
                    code /= 6;
                }
                assert_eq!(part2(&program), part2_simulated(&program), "{program:?}");
            }
        }
    }

    mod regression {
        use super::*;

        const ANSWERS: (usize, usize) = (3937, 6397);

        #[test]
        fn test() {
            let raw = aoc_harness::input!(2);
            let input = generator(raw.as_bytes());

            assert_eq!(part1(&input), ANSWERS.0);
            assert_eq!(part2(&input), ANSWERS.1);
        }
    }
}
