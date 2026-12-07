use aoc_harness::{aoc, aoc_generator};
use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{alpha1, char},
    sequence::{preceded, separated_pair},
};
use rustc_hash::FxHashMap as HashMap;
use z3::{
    SatResult, Solver,
    ast::{Bool, Real},
};

use crate::common::{
    nom::{nom_i64, nom_lines, process_input},
    sstr::{SStr, TryToSStr},
};

type Name = SStr<6>;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum InstructionType {
    At(i64, i64),
    Delta(i64, i64, Name),
    Between(Name, Name),
}

impl InstructionType {
    fn parse(input: &str) -> IResult<&str, (Name, Self)> {
        let name = Self::parse_name;
        let coordinates = || separated_pair(nom_i64, char(','), nom_i64);

        let instruction = alt((
            preceded(tag("at "), coordinates()).map(|(x, y)| Self::At(x, y)),
            separated_pair(coordinates(), tag(" from "), name)
                .map(|((dx, dy), reference)| Self::Delta(dx, dy, reference)),
            preceded(tag("between "), separated_pair(name, tag(" and "), name))
                .map(|(first, second)| Self::Between(first, second)),
        ));

        separated_pair(name, tag(" is "), instruction).parse(input)
    }

    fn parse_name(input: &str) -> IResult<&str, Name> {
        alpha1.map_opt(str::try_to_sstr).parse(input)
    }
}

pub type Instructions = HashMap<Name, InstructionType>;

fn evaluate(inst: &mut Instructions, value: Name) -> (i64, i64) {
    let it = inst.get(&value).copied().unwrap();

    match it {
        InstructionType::At(x, y) => (x, y),
        InstructionType::Delta(dx, dy, a) => {
            let mut z = evaluate(inst, a);
            z.0 += dx;
            z.1 += dy;
            inst.insert(value, InstructionType::At(z.0, z.1));
            z
        }
        InstructionType::Between(a, b) => {
            let a = evaluate(inst, a);
            let b = evaluate(inst, b);
            let c = ((a.0 + b.0) / 2, (a.1 + b.1) / 2);
            inst.insert(value, InstructionType::At(c.0, c.1));
            c
        }
    }
}

#[aoc_generator(day7)]
pub fn generator(input: &str) -> Vec<(Name, InstructionType)> {
    process_input(nom_lines(InstructionType::parse))(input)
}

#[aoc(day7, part1)]
pub fn part1(instructions: &[(Name, InstructionType)]) -> String {
    let mut m = instructions.iter().copied().collect();
    let shovel = evaluate(&mut m, "SHOVEL".into());
    format!("{},{}", shovel.0, shovel.1)
}

#[aoc(day7, part2)]
pub fn part2(instructions: &[(Name, InstructionType)]) -> String {
    let solver = Solver::new_for_logic("QF_LRA").unwrap();
    let coordinate = |name: Name, axis| Real::new_const(format!("{name}_{axis}"));
    let number = |value| Real::from_rational(value, 1);
    let two = number(2);

    for (component, axis) in ["x", "y"].into_iter().enumerate() {
        for &(name, instruction) in instructions {
            let point = coordinate(name, axis);
            let clue = match instruction {
                InstructionType::At(x, y) => point.eq(number([x, y][component])),
                InstructionType::Delta(dx, dy, reference) => {
                    point.eq(coordinate(reference, axis) + number([dx, dy][component]))
                }
                InstructionType::Between(first, second) => {
                    (point * &two).eq(coordinate(first, axis) + coordinate(second, axis))
                }
            };
            solver.assert(clue);
        }
    }

    assert_eq!(
        solver.check(),
        SatResult::Sat,
        "Z3 could not solve the clues"
    );
    let model = solver.get_model().unwrap();
    let [x, y] = ["x", "y"].map(|axis| coordinate(Name::from("X"), axis));
    let [x_value, y_value] = [&x, &y].map(|coordinate| model.eval(coordinate, true).unwrap());

    let different = Bool::or(&[x.ne(&x_value), y.ne(&y_value)]);
    assert_eq!(
        solver.check_assumptions(&[different]),
        SatResult::Unsat,
        "the clues do not fix X",
    );

    let [x, y] = [x_value, y_value].map(|value| {
        value
            .as_rational()
            .filter(|&(_, denominator)| denominator == 1)
            .expect("expected an integer coordinate")
            .0
    });
    format!("{x},{y}")
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
";

    #[test]
    fn parses_all_instruction_types() {
        let raw =
            "ABCDEA is at 12,34\nABCDEB is +5,-6 from ABCDEA\nCC is between ABCDEA and ABCDEB\n";
        let first = Name::from("ABCDEA");
        let second = Name::from("ABCDEB");

        let input = generator(raw);

        assert_eq!(
            input,
            [
                (first, InstructionType::At(12, 34)),
                (second, InstructionType::Delta(5, -6, first)),
                (Name::from("CC"), InstructionType::Between(first, second)),
            ]
        );
    }

    #[test]
    fn part1_keeps_last_instruction_for_repeated_name() {
        let input = generator("SHOVEL is at 12,34\nSHOVEL is at 56,78");

        assert_eq!(part1(&input), "56,78");
    }

    #[test]
    fn part1_test() {
        let input = generator(SAMPLE);

        assert_eq!(part1(&input), "10185,13797");
    }

    mod regression {
        use super::*;

        const ANSWERS: (&str, &str) = ("15589,12211", "15026,12341");

        #[test]
        fn test() {
            let input = generator(&aoc_harness::input!(7));

            assert_eq!(part1(&input), ANSWERS.0);
            assert_eq!(part2(&input), ANSWERS.1);
        }
    }
}
