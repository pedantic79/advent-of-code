use aoc_harness::{aoc, aoc_generator};
use itertools::iterate;
use rayon::{
    iter::{IntoParallelRefIterator, ParallelIterator},
    slice::ParallelSlice,
};

use crate::common::parse::parse_lines;

#[aoc_generator(day22)]
pub fn generator(input: &str) -> Vec<u64> {
    parse_lines(input)
}

fn secret_number(mut s: u64) -> u64 {
    s = ((s * 64) ^ s) % 16777216;
    s = ((s / 32) ^ s) % 16777216;
    s = ((s * 2048) ^ s) % 16777216;
    s
}

#[aoc(day22, part1)]
pub fn part1(inputs: &[u64]) -> u64 {
    inputs
        .par_iter()
        .map(|n| iterate(*n, |s| secret_number(*s)).nth(2000).unwrap())
        .sum()
}

/// Four price changes, each in -9..=9, packed as base-19 digits.
const PATTERNS: usize = 19 * 19 * 19 * 19;

/// Adds each monkey's first sale price for every pattern to `totals`.
/// `seen[p]` holds one past the index of the last monkey that sold on `p`.
fn add_first_sales(monkeys: &[u64], totals: &mut [u32], seen: &mut [u32]) {
    for (m, &start) in (1..).zip(monkeys) {
        let mut secret = start;
        let mut prev = (secret % 10) as usize;
        let mut pattern = 0;
        for i in 0..2000 {
            secret = secret_number(secret);
            let price = (secret % 10) as usize;
            pattern = (pattern * 19 + price + 9 - prev) % PATTERNS;
            prev = price;
            if i >= 3 && seen[pattern] != m {
                seen[pattern] = m;
                totals[pattern] += price as u32;
            }
        }
    }
}

#[aoc(day22, part2)]
pub fn part2(inputs: &[u64]) -> u64 {
    let chunk = inputs.len().div_ceil(rayon::current_num_threads()).max(1);
    inputs
        .par_chunks(chunk)
        .map(|monkeys| {
            let mut totals = vec![0; PATTERNS];
            add_first_sales(monkeys, &mut totals, &mut vec![0; PATTERNS]);
            totals
        })
        .reduce_with(|mut a, b| {
            a.iter_mut().zip(b).for_each(|(a, b)| *a += b);
            a
        })
        .and_then(|totals| totals.into_iter().max())
        .map(u64::from)
        .unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE1: &str = r"1
10
100
2024";

    const SAMPLE2: &str = r"1
2
3
2024";

    #[test]
    pub fn input_test() {
        println!("{:?}", generator(SAMPLE1));

        // assert_eq!(generator(SAMPLE), Object());
    }

    #[test]
    pub fn part1_test() {
        assert_eq!(part1(&generator(SAMPLE1)), 37327623);
    }

    #[test]
    pub fn part2_test() {
        assert_eq!(part2(&generator(SAMPLE2)), 23);
    }

    mod regression {
        use super::*;

        const ANSWERS: (u64, u64) = (16619522798, 1854);

        #[test]
        pub fn test() {
            let raw = aoc_harness::input!(22);
            let input = raw.as_str();
            let output = generator(input);

            assert_eq!(part1(&output), ANSWERS.0);
            assert_eq!(part2(&output), ANSWERS.1);
        }
    }
}
