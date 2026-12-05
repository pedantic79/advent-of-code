use aoc_harness::{aoc, aoc_generator};

use crate::common::grid::Grid;

const TREE: u8 = b'#';

#[aoc_generator(day3)]
pub fn generator(input: &[u8]) -> Grid<&[u8]> {
    Grid::from_bytes(input)
}

#[aoc(day3, part1)]
pub fn part1(grid: &Grid<&[u8]>) -> usize {
    let mut count = 0;
    for (r, row) in grid.rows().enumerate() {
        let trees: Vec<usize> = (0..row.len()).filter(|&c| row[c] == TREE).collect();
        for (i, &c1) in trees.iter().enumerate() {
            for &c2 in &trees[i + 1..] {
                let r2 = r + (c2 - c1);
                if grid.get(r2, c1) == Some(&TREE) && grid.get(r2, c2) == Some(&TREE) {
                    count += 1;
                }
            }
        }
    }
    count
}

#[aoc(day3, part2)]
pub fn part2(grid: &Grid<&[u8]>) -> usize {
    let is_tree = |r: isize, c: isize| grid.get_signed(r, c) == Some(&TREE);
    let trees: Vec<(isize, isize)> = grid
        .positions(|&b| b == TREE)
        .map(|(r, c)| (r as isize, c as isize))
        .collect();

    // Each directed edge p -> q, turned a quarter, gives the other two corners.
    // Every square is found once from each of its four edges.
    let mut count = 0;
    for &(pr, pc) in &trees {
        for &(qr, qc) in &trees {
            let (dr, dc) = (qr - pr, qc - pc);
            if (dr, dc) == (0, 0) {
                continue;
            }
            if is_tree(pr - dc, pc + dr) && is_tree(qr - dc, qc + dr) {
                count += 1;
            }
        }
    }
    count / 4
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_test() {
        for (map, expected) in [
            ("#...#\n.....\n.....\n.....\n#...#", 1),
            (".#..#\n.....\n.....\n.#..#\n.....", 1),
            (".....\n.....\n.##..\n.##..\n.....", 1),
            ("#.###\n.##.#\n##.##\n.#.#.\n.##.#", 1),
            ("#..#\n.##.\n.##.\n#..#", 2),
            ("#...#\n.....\n..#.#\n.....\n#.#.#", 2),
            (
                "#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#",
                2,
            ),
            (".##..\n.##.#\n.....\n#.##.\n..##.", 2),
            ("#.#.#\n.....\n#.#.#\n.....\n#.#.#", 5),
            ("#####\n#####\n#####\n#####\n#####", 30),
        ] {
            assert_eq!(part1(&generator(map.as_bytes())), expected, "{map}");
        }
    }

    #[test]
    fn part2_test() {
        for (map, expected) in [
            ("#...#\n.....\n.....\n.....\n#...#", 1),
            (".#...\n....#\n.....\n#....\n...#.", 1),
            ("..#..\n.....\n#...#\n.....\n..#..", 1),
            (
                "....#..\n.......\n#......\n.......\n......#\n.......\n..#....",
                1,
            ),
            (
                "#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#",
                6,
            ),
            (
                "..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..",
                6,
            ),
            ("#.###\n.##.#\n##.##\n.#.#.\n.##.#", 5),
            (
                "#######\n#######\n#######\n#######\n#######\n#######\n#######",
                196,
            ),
        ] {
            assert_eq!(part2(&generator(map.as_bytes())), expected, "{map}");
        }
    }

    mod regression {
        use super::*;

        const ANSWERS: (usize, usize) = (408, 2529);

        #[test]
        fn test() {
            let raw = aoc_harness::input!(3);
            let input = generator(raw.as_bytes());

            assert_eq!(part1(&input), ANSWERS.0);
            assert_eq!(part2(&input), ANSWERS.1);
        }
    }
}
