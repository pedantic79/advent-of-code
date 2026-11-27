use aoc_harness::{aoc, aoc_generator};

#[derive(Debug, PartialEq)]
pub struct Day20 {
    /// Output pixel for each 9-bit neighbourhood index.
    enhancement: [u8; 512],
    /// Row-major 0/1 pixels of the input image.
    pixels: Vec<u8>,
    width: usize,
    height: usize,
}

#[aoc_generator(day20)]
pub fn generator(input: &[u8]) -> Option<Day20> {
    let split = input.windows(2).position(|w| w == b"\n\n")?;
    let (rule, image) = (&input[..split], &input[split + 2..]);
    let enhancement: [u8; 512] = rule
        .iter()
        .map(|&b| u8::from(b == b'#'))
        .collect::<Vec<_>>()
        .try_into()
        .ok()?;

    let rows: Vec<&[u8]> = image
        .split(|&b| b == b'\n')
        .filter(|l| !l.is_empty())
        .collect();
    let width = rows.first()?.len();
    if rows.iter().any(|r| r.len() != width) {
        return None;
    }
    let pixels = rows
        .iter()
        .flat_map(|r| r.iter().map(|&b| u8::from(b == b'#')))
        .collect();

    Some(Day20 {
        enhancement,
        pixels,
        width,
        height: rows.len(),
    })
}

/// Enhances the image `steps` times and counts lit pixels, or returns `None`
/// when the infinite background is lit at the end.
///
/// The image lives in a fixed buffer padded by `steps + 1` cells per side.
/// After `k` steps only the input region grown by `k` cells can differ from
/// the infinite background, so each step recomputes just that region and
/// fills the rest of the buffer with the new background value.
fn solve(input: &Day20, steps: usize) -> Option<usize> {
    let pad = steps + 1;
    let stride = input.width + 2 * pad;
    let rows = input.height + 2 * pad;

    let mut cur = vec![0u8; stride * rows];
    for (y, row) in input.pixels.chunks_exact(input.width).enumerate() {
        let start = (y + pad) * stride + pad;
        cur[start..start + input.width].copy_from_slice(row);
    }
    let mut next = vec![0u8; stride * rows];
    let mut background = 0u8;

    for k in 1..=steps {
        let new_background = input.enhancement[if background == 0 { 0 } else { 511 }];
        next.fill(new_background);

        let (y0, y1) = (pad - k, pad + input.height + k);
        let (x0, x1) = (pad - k, pad + input.width + k);
        for y in y0..y1 {
            let up = &cur[(y - 1) * stride..y * stride];
            let mid = &cur[y * stride..(y + 1) * stride];
            let down = &cur[(y + 1) * stride..(y + 2) * stride];
            let column = |x: usize| {
                (usize::from(up[x]) << 6) | (usize::from(mid[x]) << 3) | usize::from(down[x])
            };

            let out = &mut next[y * stride..(y + 1) * stride];
            let mut index = (column(x0 - 1) << 1) | column(x0);
            for (x, pixel) in (x0..x1).zip(&mut out[x0..x1]) {
                index = ((index << 1) & 0b110_110_110) | column(x + 1);
                *pixel = input.enhancement[index];
            }
        }

        std::mem::swap(&mut cur, &mut next);
        background = new_background;
    }

    (background == 0).then(|| cur.iter().map(|&p| usize::from(p)).sum())
}

#[aoc(day20, part1)]
pub fn part1(input: &Day20) -> Option<usize> {
    solve(input, 2)
}

#[aoc(day20, part2)]
pub fn part2(input: &Day20) -> Option<usize> {
    solve(input, 50)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r"..#.#..#####.#.#.#.###.##.....###.##.#..###.####..#####..#....#..#..##..###..######.###...####..#..#####..##..#.#####...##.#.#..#.##..#.#......#.###.######.###.####...#.##.##..#..#..#####.....#.#....###..#.##......#.....#..#..#..##..#...##.######.####.####.#.#...#.......#..#.#.#...####.##.#......#..#...##.#.##..#...##.#.##..###.#......#.#.......#.#.#.####.###.##...#.....####.#..#..#.##.#....##..#.####....##...##..#...#......#.#.......#.......##..####..#...#.#.#...##..#.#..###..#####........#..####......#..#

#..#.
#....
##..#
..#..
..###";

    fn sample() -> Day20 {
        generator(SAMPLE.as_bytes()).unwrap()
    }

    #[test]
    pub fn test_generator() {
        let d = sample();
        assert_eq!((d.width, d.height), (5, 5));
        assert_eq!(d.pixels.iter().filter(|&&p| p == 1).count(), 10);
        assert_eq!(d.enhancement[34], 1);
    }

    /// A rule that lights the empty neighbourhood makes the infinite
    /// background blink; it must be dark again after an even step count.
    #[test]
    pub fn test_blinking_background() {
        let mut d = sample();
        d.enhancement[0] = 1;
        d.enhancement[511] = 0;
        assert_eq!(solve(&d, 1), None);
        assert!(solve(&d, 2).is_some());

        d.enhancement[511] = 1;
        assert_eq!(solve(&d, 2), None);
    }

    #[test]
    pub fn test1() {
        assert_eq!(part1(&sample()), Some(35));
    }

    #[test]
    pub fn test2() {
        assert_eq!(part2(&sample()), Some(3351));
    }

    mod regression {
        use super::*;

        const ANSWERS: (usize, usize) = (5622, 20395);

        #[test]
        pub fn test() {
            let raw = aoc_harness::input!(20);
            let input = generator(raw.as_bytes()).unwrap();

            assert_eq!(part1(&input), Some(ANSWERS.0));
            assert_eq!(part2(&input), Some(ANSWERS.1));
        }
    }
}
