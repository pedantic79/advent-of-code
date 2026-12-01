use aoc_harness::{aoc, aoc_generator};

use crate::common::{HashMapExt, parse::parse_lines_fn};
use rustc_hash::FxHashMap as HashMap;

#[aoc_generator(day1)]
pub fn generator(input: &str) -> Vec<u64> {
    parse_lines_fn(input, |line| line.parse().unwrap())
}

fn counts_by_frequency(ids: &[u64]) -> Vec<(u64, usize)> {
    let mut counts: HashMap<u64, usize> = HashMap::new();
    for &id in ids {
        *counts.entry(id).or_default() += 1;
    }

    let mut by_count: Vec<_> = counts.into_iter().collect();
    by_count.sort_unstable_by_key(|&(_, count)| std::cmp::Reverse(count));
    by_count
}

#[aoc(day1, part1)]
pub fn part1(ids: &[u64]) -> u64 {
    counts_by_frequency(ids)
        .iter()
        .take(3)
        .map(|&(id, _)| id)
        .product()
}

#[aoc(day1, part2)]
pub fn part2(ids: &[u64]) -> u64 {
    counts_by_frequency(ids)
        .iter()
        .rev()
        .take(3)
        .map(|&(id, _)| id)
        .product()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "57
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
    fn part1_test() {
        let input = generator(SAMPLE);

        assert_eq!(part1(&input), 186_276);
    }

    #[test]
    fn part2_test() {
        let input = generator(SAMPLE);

        assert_eq!(part2(&input), 193_050);
    }

    mod regression {
        use super::*;

        const ANSWERS: (u64, u64) = (108_962_172, 7_919_340);

        #[test]
        fn test() {
            let raw = aoc_harness::input!(1);
            let input = generator(&raw);

            assert_eq!(part1(&input), ANSWERS.0);
            assert_eq!(part2(&input), ANSWERS.1);
        }
    }
}
