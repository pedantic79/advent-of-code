use aoc_harness::{aoc, aoc_generator};
use bitvec::bitvec;

use crate::common::parse::parse_split;

/// Numbers below this come up again and again, so their `last_turn` slots stay in cache.
const SMALL: u32 = 1 << 16;

#[aoc_generator(day15)]
pub fn generator(input: &str) -> Vec<u32> {
    parse_split(input, ',')
}

/// Plays the memory game and returns the number spoken on turn `turns`.
///
/// `last_turn` holds a `u32` per number: a smaller table means fewer cache misses, which is
/// what bounds the 30M-turn game. Large numbers are almost always being spoken for the
/// first time, so `seen` (a cache-sized bitset) answers "spoken before?" for them, and the
/// table is only written. A write doesn't stall the next turn the way a read would.
fn play(starting: &[u32], turns: u32) -> u32 {
    let (&last, earlier) = starting.split_last().unwrap();

    // `last_turn[n]` is the turn `n` was last spoken, or 0 if it hasn't been spoken.
    let mut last_turn = vec![0; turns as usize];
    let mut seen = bitvec![0; turns as usize];
    for (turn, &n) in (1..).zip(earlier) {
        last_turn[n as usize] = turn;
        seen.set(n as usize, true);
    }

    // Each turn, `current` is the number just spoken on `turn`.
    let mut current = last;
    for turn in starting.len() as u32..turns {
        let n = current as usize;
        current = if current >= SMALL && !seen.replace(n, true) {
            last_turn[n] = turn;
            0
        } else {
            match std::mem::replace(&mut last_turn[n], turn) {
                0 => 0,
                previous => turn - previous,
            }
        };
    }

    current
}

#[aoc(day15, part1)]
pub fn part1(inputs: &[u32]) -> u32 {
    play(inputs, 2020)
}

#[aoc(day15, part2)]
pub fn part2(inputs: &[u32]) -> u32 {
    play(inputs, 30_000_000)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    pub fn input_test() {
        assert_eq!(generator("0,3,6"), vec![0, 3, 6]);
    }

    #[test]
    pub fn part1_test() {
        for (input, expected) in [
            ("0,3,6", 436),
            ("1,3,2", 1),
            ("2,1,3", 10),
            ("1,2,3", 27),
            ("2,3,1", 78),
            ("3,2,1", 438),
            ("3,1,2", 1836),
        ] {
            assert_eq!(part1(&generator(input)), expected, "{input}");
        }
    }

    #[test]
    pub fn part2_test() {
        assert_eq!(part2(&generator("0,3,6")), 175_594);
    }

    mod regression {
        use super::*;

        const ANSWERS: (u32, u32) = (1618, 548_531);

        #[test]
        pub fn test() {
            let input = aoc_harness::input!(15);
            let output = generator(&input);

            assert_eq!(part1(&output), ANSWERS.0);
            assert_eq!(part2(&output), ANSWERS.1);
        }
    }
}
