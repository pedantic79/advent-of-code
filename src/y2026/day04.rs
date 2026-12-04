use aoc_harness::{aoc, aoc_generator};

#[aoc_generator(day4)]
pub fn generator(input: &str) -> Vec<Vec<u8>> {
    input.lines().map(|line| line.as_bytes().to_vec()).collect()
}

/// Whether repeating the first `period` colors can reproduce every legible color.
fn fits_period(barcode: &[u8], period: usize) -> bool {
    (0..period).all(|start| {
        let mut known = barcode[start..]
            .iter()
            .step_by(period)
            .filter(|&&b| b != b'?');
        known.next().is_none_or(|&first| known.all(|&b| b == first))
    })
}

fn min_instructions(barcode: &[u8]) -> usize {
    (1..=barcode.len())
        .find(|&period| fits_period(barcode, period))
        .unwrap_or(1)
}

#[aoc(day4, part1)]
pub fn part1(barcodes: &[Vec<u8>]) -> usize {
    barcodes.iter().map(|b| min_instructions(b)).sum()
}

#[aoc(day4, part2)]
pub fn part2(barcodes: &[Vec<u8>]) -> usize {
    min_instructions(&barcodes.concat())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

    #[test]
    fn part1_test() {
        let input = generator(SAMPLE);

        assert_eq!(part1(&input), 16);
    }

    const SAMPLE_2: &str = "\
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";

    #[test]
    fn part2_test() {
        let input = generator(SAMPLE_2);

        assert_eq!(part2(&input), 16);
    }

    mod regression {
        use super::*;

        const ANSWERS: (usize, usize) = (8126, 1746);

        #[test]
        fn test() {
            let raw = aoc_harness::input!(4);
            let input = generator(&raw);

            assert_eq!(part1(&input), ANSWERS.0);
            assert_eq!(part2(&input), ANSWERS.1);
        }
    }
}
