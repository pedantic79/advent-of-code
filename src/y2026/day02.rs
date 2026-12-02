use aoc_harness::{aoc, aoc_generator};

const COLORS: &[u8; 6] = b"roygbv";

#[aoc_generator(day2)]
pub fn generator(input: &[u8]) -> Vec<usize> {
    // convert the input to a vector of indices into COLORS, which is easier to work with than the raw bytes
    input
        .iter()
        .map(|&c| COLORS.iter().position(|&color| color == c).unwrap())
        .collect()
}

#[aoc(day2, part1)]
pub fn part1(program: &[usize]) -> usize {
    let mut position = 0;
    let mut distance = 0;
    for &color in program {
        // Distance to the next waypoint strictly ahead: 1..=6.
        let step = (color + 6 - position - 1) % 6 + 1;
        distance += step;
        position = color;
    }
    distance
}

#[aoc(day2, part2)]
pub fn part2(program: &[usize]) -> usize {
    // count the number of waypoints of each color
    let mut counts = [0usize; 6];
    for &color in program {
        counts[color] += 1;
    }

    let mut position = 0;
    let mut distance = 0;
    for _ in program {
        // The same color is 6 away, the previous color 5, and so on.
        let (step, color) = (0..6)
            .map(|back| (6 - back, (position + 6 - back) % 6))
            .find(|&(_, color)| counts[color] > 0)
            .unwrap();
        counts[color] -= 1;
        distance += step;
        position = color;
    }
    distance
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
