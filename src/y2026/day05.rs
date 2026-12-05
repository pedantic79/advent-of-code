use std::str::FromStr;

use aoc_harness::{aoc, aoc_generator};
use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::{tag, take_while1},
    character::complete::char,
    combinator::{all_consuming, value},
    multi::separated_list0,
    sequence::{delimited, preceded, separated_pair},
};
use rustc_hash::FxHashSet as HashSet;

use crate::common::nom::nom_u64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    Number(u64),
    Multiply(u64),
    Divide(u64),
    Replace(u64, u64),
    Octal,
    Backspace,
}

impl Button {
    fn press(self, value: u64) -> Option<u64> {
        match self {
            Self::Number(number) => format!("{value}{number}").parse().ok(),
            Self::Multiply(factor) => value.checked_mul(factor),
            Self::Divide(divisor) => value.checked_div(divisor),
            Self::Replace(from, to) => value
                .to_string()
                .replace(&from.to_string(), &to.to_string())
                .parse()
                .ok(),
            Self::Octal => format!("{value:o}").parse().ok(),
            Self::Backspace => Some(value / 10),
        }
    }

    fn parse(input: &str) -> IResult<&str, Self> {
        let operation = alt((
            preceded(char('*'), nom_u64).map(Self::Multiply),
            preceded(char('/'), nom_u64).map(Self::Divide),
            separated_pair(nom_u64, tag("->"), nom_u64).map(|(from, to)| Self::Replace(from, to)),
            nom_u64.map(Self::Number),
            value(Self::Octal, tag("oct")),
            value(Self::Backspace, tag("bksp")),
        ));

        delimited(char('['), operation, char(']')).parse(input)
    }
}

impl FromStr for Button {
    type Err = nom::Err<nom::error::Error<String>>;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        all_consuming(Self::parse)
            .parse(s)
            .map(|(_, button)| button)
            .map_err(|error| error.map_input(str::to_owned))
    }
}

#[aoc_generator(day5)]
pub fn generator(input: &str) -> Result<Vec<Button>, <Button as FromStr>::Err> {
    let whitespace = take_while1(char::is_whitespace);

    all_consuming(separated_list0(whitespace, Button::parse))
        .parse(input.trim())
        .map(|(_, buttons)| buttons)
        .map_err(|error| error.map_input(str::to_owned))
}

fn reachable_sum(buttons: &[Button], press_limit: Option<usize>, display_limit: u64) -> u64 {
    let mut seen = HashSet::from_iter([0]);
    let mut frontier = vec![0];
    let mut presses = 0;

    while !frontier.is_empty() && press_limit.is_none_or(|limit| presses < limit) {
        let mut next = Vec::new();
        for value in frontier {
            for &button in buttons {
                // An over-limit press leaves the already-seen display in place.
                if let Some(value) = button.press(value)
                    && value <= display_limit
                    && seen.insert(value)
                {
                    next.push(value);
                }
            }
        }
        frontier = next;
        presses += 1;
    }

    seen.into_iter().sum()
}

#[aoc(day5, part1)]
pub fn part1(buttons: &[Button]) -> u64 {
    reachable_sum(buttons, Some(3), u64::MAX)
}

#[aoc(day5, part2)]
pub fn part2(buttons: &[Button]) -> u64 {
    reachable_sum(buttons, None, 9_999)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn parse_buttons() {
        let input = " [9] [*9]\t[/2]\n[1->9] [oct] [bksp]\r\n";

        let buttons = generator(input).unwrap();

        assert_eq!(
            buttons,
            [
                Button::Number(9),
                Button::Multiply(9),
                Button::Divide(2),
                Button::Replace(1, 9),
                Button::Octal,
                Button::Backspace,
            ],
        );
    }

    #[test]
    fn rejects_invalid_buttons() {
        for input in ["9", "[1->]", "[octal]", "[9] [bksp]"] {
            assert!(input.parse::<Button>().is_err(), "accepted {input:?}");
        }

        for input in ["[9][bksp]", "[9] [1->]"] {
            assert!(generator(input).is_err(), "accepted {input:?}");
        }
    }

    #[test]
    fn part1_test() {
        let input = generator(SAMPLE).unwrap();

        assert_eq!(part1(&input), 4268);
    }

    #[test]
    fn part1_multi_digit_buttons() {
        let input = generator("[12] [12->7]").unwrap();

        assert_eq!(part1(&input), 123_232);
    }

    #[test]
    fn part2_test() {
        let input = generator(SAMPLE).unwrap();

        assert_eq!(part2(&input), 35_332_647);
    }

    #[test]
    fn part2_searches_past_nine_presses_and_blocks_five_digits() {
        let input = generator("[0->8192] [/2] [10000]").unwrap();

        assert_eq!(part2(&input), 16_383);
    }

    mod regression {
        use super::*;

        const ANSWERS: (u64, u64) = (27_059, 41_879_145);

        #[test]
        fn test() {
            let raw = aoc_harness::input!(5);
            let input = generator(&raw).unwrap();

            assert_eq!(part1(&input), ANSWERS.0);
            assert_eq!(part2(&input), ANSWERS.1);
        }
    }
}
