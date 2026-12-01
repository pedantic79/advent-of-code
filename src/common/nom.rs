use std::fmt::Debug;

use nom::{
    AsChar, Compare, IResult, Input, Parser,
    character::complete::newline,
    combinator::{all_consuming, map, opt},
    error::{ErrorKind, ParseError},
    multi::separated_list0,
    sequence::terminated,
};

/// parser for `usize` that is a  wrapper around [u64](https://docs.rs/nom/latest/nom/character/complete/fn.u64.html).
/// This is only defined on 64-bit systems.
#[cfg(target_pointer_width = "64")]
pub fn nom_usize<T>(s: T) -> IResult<T, usize>
where
    T: Input,
    <T as Input>::Item: AsChar,
{
    map(nom::character::complete::u64, |x| x as usize).parse(s)
}

/// parser for `isize` that is a  wrapper around [i64](https://docs.rs/nom/latest/nom/character/complete/fn.i64.html).
/// This is only defined on 64-bit systems.
#[cfg(target_pointer_width = "64")]
pub fn nom_isize<T>(s: T) -> IResult<T, isize>
where
    T: Input + Clone,
    <T as Input>::Item: AsChar,
    T: for<'a> Compare<&'a [u8]>,
{
    map(nom::character::complete::i64, |x| x as isize).parse(s)
}

macro_rules! uints {
    ($($n:ident, $t:tt)+) => {
        $(
            #[inline(always)]
            pub fn $n<T>(s: T) -> IResult<T, $t>
            where
                T: Input,
                <T as Input>::Item: AsChar,
            {
                nom::character::complete::$t(s)
            }
        )+
    };
}

uints! { nom_u8,u8 nom_u16,u16 nom_u32,u32 nom_u64,u64 nom_u128,u128}

macro_rules! ints {
    ($($n:ident, $t:tt)+) => {
        $(
            #[inline(always)]
            pub fn $n<T, E: ParseError<T>>(s: T) -> IResult<T, $t, E>
                where
                T: Input + Clone,
                <T as Input>::Item: AsChar,
                T: for <'a> Compare<&'a[u8]>,
            {
                nom::character::complete::$t(s)
            }
        )+
    };
}

ints! { nom_i8,i8 nom_i16,i16 nom_i32,i32 nom_i64,i64 nom_i128,i128}

pub fn process_input<F, I, R, E>(mut f: F) -> impl FnMut(I) -> R
where
    I: Compare<I> + Input + Clone,
    F: Parser<I, Output = R, Error = E>,
    E: ParseError<I> + Debug,
    <I as Input>::Item: AsChar,
{
    move |i: I| {
        all_consuming(optional_trailing_nl(|x| f.parse(x)))
            .parse(i)
            .unwrap()
            .1
    }
}

pub fn optional_trailing_nl<F, I, R, E>(mut f: F) -> impl Parser<I, Output = R, Error = E>
where
    I: Compare<I> + Input + Clone,
    F: Parser<I, Output = R, Error = E>,
    E: ParseError<I>,
    <I as Input>::Item: AsChar,
{
    move |i: I| terminated(|x| f.parse(x), opt(newline)).parse(i)
}

pub fn nom_lines<F, I, R, E>(mut f: F) -> impl Parser<I, Output = Vec<R>, Error = E>
where
    I: Compare<I> + Input + Clone,
    F: Parser<I, Output = R, Error = E>,
    E: ParseError<I>,
    <I as Input>::Item: AsChar,
{
    move |i: I| separated_list0(newline, |x| f.parse(x)).parse(i)
}

pub fn fold_separated_list0<I, O, O2, E, F, G, H, R, S>(
    mut sep: S,
    mut f: F,
    mut init: H,
    mut combiner: G,
) -> impl Parser<I, Output = R, Error = E>
where
    I: Clone + Input,
    F: Parser<I, Output = O, Error = E>,
    S: Parser<I, Output = O2, Error = E>,
    E: ParseError<I>,
    G: FnMut(R, O) -> R,
    H: FnMut() -> R,
{
    move |mut i: I| {
        let mut res = init();

        match f.parse(i.clone()) {
            Err(nom::Err::Error(_)) => return Ok((i, res)),
            Err(e) => return Err(e),
            Ok((i1, o)) => {
                res = combiner(res, o);
                i = i1;
            }
        }

        loop {
            let len = i.input_len();
            match sep.parse(i.clone()) {
                Err(nom::Err::Error(_)) => return Ok((i, res)),
                Err(e) => return Err(e),
                Ok((i1, _)) => {
                    // infinite loop check: the parser must always consume
                    if i1.input_len() == len {
                        return Err(nom::Err::Error(E::from_error_kind(
                            i1,
                            ErrorKind::SeparatedList,
                        )));
                    }

                    match f.parse(i1.clone()) {
                        Err(nom::Err::Error(_)) => return Ok((i, res)),
                        Err(e) => return Err(e),
                        Ok((i2, o)) => {
                            res = combiner(res, o);
                            i = i2;
                        }
                    }
                }
            }
        }
    }
}

pub fn fold_separated_list1<I, O, O2, E, F, G, H, R, S>(
    mut sep: S,
    mut f: F,
    mut init: H,
    mut combiner: G,
) -> impl Parser<I, Output = R, Error = E>
where
    I: Clone + Input,
    F: Parser<I, Output = O, Error = E>,
    S: Parser<I, Output = O2, Error = E>,
    E: ParseError<I>,
    G: FnMut(R, O) -> R,
    H: FnMut() -> R,
{
    move |mut i: I| {
        let mut res = init();

        // Parse the first element
        match f.parse(i.clone()) {
            Err(e) => return Err(e),
            Ok((i1, o)) => {
                res = combiner(res, o);
                i = i1;
            }
        }

        loop {
            let len = i.input_len();
            match sep.parse(i.clone()) {
                Err(nom::Err::Error(_)) => return Ok((i, res)),
                Err(e) => return Err(e),
                Ok((i1, _)) => {
                    // infinite loop check: the parser must always consume
                    if i1.input_len() == len {
                        return Err(nom::Err::Error(E::from_error_kind(
                            i1,
                            ErrorKind::SeparatedList,
                        )));
                    }

                    match f.parse(i1.clone()) {
                        Err(nom::Err::Error(_)) => return Ok((i, res)),
                        Err(e) => return Err(e),
                        Ok((i2, o)) => {
                            res = combiner(res, o);
                            i = i2;
                        }
                    }
                }
            }
        }
    }
}

#[cfg(feature = "common_test")]
#[cfg(test)]
mod tests {
    use nom::character::complete::char;

    use super::*;

    #[test]
    fn test_nom_integers() {
        assert_eq!(nom_usize("123"), Ok(("", 123)));
        assert_eq!(nom_isize("-456"), Ok(("", -456)));
        assert_eq!(nom_u8("12"), Ok(("", 12)));
        assert_eq!(
            nom_i8::<&str, nom::error::Error<&str>>("-34"),
            Ok(("", -34))
        );
    }

    #[test]
    fn test_process_input() {
        let mut p = process_input(nom_usize);
        assert_eq!(p("123\n"), 123);
        assert_eq!(p("456"), 456);
    }

    #[test]
    fn test_optional_trailing_nl() {
        let mut parser = optional_trailing_nl(nom_usize);
        assert_eq!(parser.parse("123\n"), Ok(("", 123)));
        assert_eq!(parser.parse("456"), Ok(("", 456)));
    }

    #[test]
    fn test_nom_lines() {
        let mut parser = nom_lines(nom_usize);
        assert_eq!(parser.parse("1\n2\n3"), Ok(("", vec![1, 2, 3])));
    }

    #[test]
    fn test_fold_separated_list0() {
        // Parse a comma-separated list of numbers and sum them
        let mut parser = fold_separated_list0(char(','), nom_usize, || 0usize, |acc, x| acc + x);

        assert_eq!(parser.parse("1,2,3"), Ok(("", 6)));
        assert_eq!(parser.parse(""), Ok(("", 0)));
    }

    #[test]
    fn test_fold_separated_list1() {
        // Parse at least one number in a comma-separated list and sum them
        let mut parser = fold_separated_list1(char(','), nom_usize, || 0usize, |acc, x| acc + x);

        assert_eq!(parser.parse("1,2,3"), Ok(("", 6)));
        assert!(parser.parse("").is_err());
    }
}
