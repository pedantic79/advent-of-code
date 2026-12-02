use aoc_harness::{aoc, aoc_generator};
use itertools::Itertools;
use rustc_hash::FxHashMap as HashMap;

use crate::common::{
    HashMapExt,
    nom::{nom_lines, nom_u64, process_input},
};

#[aoc_generator(day1)]
pub fn generator(input: &[u8]) -> Vec<(u64, u32)> {
    frequencies(&process_input(nom_lines(nom_u64))(input))
}

fn frequencies(ids: &[u64]) -> Vec<(u64, u32)> {
    let max = ids.iter().copied().max().unwrap_or(0);
    // Below 2^16, count in an array indexed by ID (at most 256 KiB of u32s);
    // real inputs use 3-digit IDs. Larger IDs would make that array too big,
    // so fall back to a hash map.
    if max >= 1 << 16 {
        let mut counts: HashMap<u64, u32> = HashMap::new();
        for &id in ids {
            *counts.entry(id).or_default() += 1;
        }
        return counts.into_iter().collect();
    }

    let mut counts = vec![0u32; max as usize + 1];
    for &id in ids {
        counts[id as usize] += 1;
    }
    counts
        .into_iter()
        .enumerate()
        .filter(|&(_, count)| count > 0)
        .map(|(id, count)| (id as u64, count))
        .collect()
}

fn product_of_first_three<K: Ord>(freqs: &[(u64, u32)], key: impl Fn(u32) -> K) -> u64 {
    freqs
        .iter()
        .k_smallest_by_key(3, |&&(_, count)| key(count))
        .map(|&(id, _)| id)
        .product()
}

#[aoc(day1, part1)]
pub fn part1(freqs: &[(u64, u32)]) -> u64 {
    product_of_first_three(freqs, std::cmp::Reverse)
}

#[aoc(day1, part2)]
pub fn part2(freqs: &[(u64, u32)]) -> u64 {
    product_of_first_three(freqs, |count| count)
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
        let input = generator(SAMPLE.as_bytes());

        assert_eq!(part1(&input), 186_276);
    }

    #[test]
    fn part2_test() {
        let input = generator(SAMPLE.as_bytes());

        assert_eq!(part2(&input), 193_050);
    }

    #[test]
    fn large_ids_use_hash_map_fallback() {
        let ids = [
            70_000, 70_000, 70_000, 5, 9, 9, 2, 1_000_000, 1_000_000, 1_000_000, 1_000_000,
        ];

        let freqs = frequencies(&ids);

        assert_eq!(part1(&freqs), 1_000_000 * 70_000 * 9);
        assert_eq!(part2(&freqs), 2 * 5 * 9);
    }

    mod regression {
        use super::*;

        const ANSWERS: (u64, u64) = (108_962_172, 7_919_340);

        #[test]
        fn test() {
            let raw = aoc_harness::input!(1);
            let input = generator(raw.as_bytes());

            assert_eq!(part1(&input), ANSWERS.0);
            assert_eq!(part2(&input), ANSWERS.1);
        }
    }
}
