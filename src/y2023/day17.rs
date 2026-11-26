use aoc_harness::{aoc, aoc_generator};

/// Ring size for Dial's bucket queue; must exceed the largest single move cost.
const BUCKETS: usize = 128;
const MASK: usize = BUCKETS - 1;

#[derive(Debug, PartialEq, Eq)]
pub struct Grid {
    cells: Vec<u8>,
    width: usize,
    height: usize,
}

#[aoc_generator(day17)]
pub fn generator(input: &str) -> Grid {
    let mut width = 0;
    let mut cells = Vec::with_capacity(input.len());
    for line in input.lines() {
        width = line.len();
        cells.extend(line.bytes().map(|b| b - b'0'));
    }
    let height = cells.len() / width.max(1);

    Grid {
        cells,
        width,
        height,
    }
}

/// Dijkstra over `(cell, axis of the last move)` states, where each edge turns
/// 90° and then moves `min..=max` cells in a straight line.
///
/// State index is `cell * 2 + axis` (0 = horizontal, 1 = vertical). Edge costs
/// are bounded by `9 * max`, so a ring of `BUCKETS` buckets is a monotone queue.
fn solve(grid: &Grid, min: usize, max: usize) -> Option<u32> {
    let (width, height) = (grid.width, grid.height);
    let target = grid.cells.len().checked_sub(1)?;
    assert!(9 * max < BUCKETS, "move cost may exceed the bucket ring");

    let mut dist = vec![u32::MAX; grid.cells.len() * 2];
    let mut buckets = vec![Vec::new(); BUCKETS];
    // The start may leave along either axis.
    dist[0] = 0;
    dist[1] = 0;
    buckets[0].extend([0u32, 1]);
    let mut pending = 2usize;
    let mut cost = 0u32;

    while pending > 0 {
        let slot = cost as usize & MASK;
        while let Some(state) = buckets[slot].pop() {
            pending -= 1;
            let state = state as usize;
            if dist[state] != cost {
                continue;
            }
            let pos = state >> 1;
            if pos == target {
                return Some(cost);
            }

            let axis = (state & 1) ^ 1;
            let (row, col) = (pos / width, pos % width);
            let (stride, forward, backward) = if axis == 0 {
                (1, width - 1 - col, col)
            } else {
                (width, height - 1 - row, row)
            };

            for (limit, delta) in [(forward, stride), (backward, stride.wrapping_neg())] {
                let mut p = pos;
                let mut next = cost;
                for step in 1..=max.min(limit) {
                    p = p.wrapping_add(delta);
                    next += u32::from(grid.cells[p]);
                    if step >= min {
                        let s = p * 2 + axis;
                        if next < dist[s] {
                            dist[s] = next;
                            buckets[next as usize & MASK].push(s as u32);
                            pending += 1;
                        }
                    }
                }
            }
        }
        cost += 1;
    }

    None
}

#[aoc(day17, part1)]
pub fn part1(grid: &Grid) -> Option<u32> {
    solve(grid, 1, 3)
}

#[aoc(day17, part2)]
pub fn part2(grid: &Grid) -> Option<u32> {
    solve(grid, 4, 10)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r"2413432311323
3215453535623
3255245654254
3446585845452
4546657867536
1438598798454
4457876987766
3637877979653
4654967986887
4564679986453
1224686865563
2546548887735
4322674655533";

    #[test]
    pub fn input_test() {
        let grid = generator(SAMPLE);
        assert_eq!((grid.width, grid.height), (13, 13));
        assert_eq!(&grid.cells[..4], &[2, 4, 1, 3]);
    }

    #[test]
    pub fn part1_test() {
        assert_eq!(part1(&generator(SAMPLE)), Some(102));
    }

    #[test]
    pub fn part2_test() {
        const SAMPLE2: &str = "111111111111
999999999991
999999999991
999999999991
999999999991";
        assert_eq!(part2(&generator(SAMPLE)), Some(94));
        assert_eq!(part2(&generator(SAMPLE2)), Some(71));
    }

    #[test]
    pub fn part2_unreachable_test() {
        // Too narrow for any 4..=10 run to land on the corner.
        assert_eq!(part2(&generator("11\n11")), None);
    }

    mod regression {
        use super::*;

        const ANSWERS: (u32, u32) = (791, 900);

        #[test]
        pub fn test() {
            let raw = aoc_harness::input!(17);
            let input = raw.as_str();
            let output = generator(input);

            assert_eq!(part1(&output), Some(ANSWERS.0));
            assert_eq!(part2(&output), Some(ANSWERS.1));
        }
    }
}
