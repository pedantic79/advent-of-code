use aoc_harness::{aoc, aoc_generator};

#[aoc_generator(day3)]
pub fn generator(input: &[u8]) -> Vec<Vec<bool>> {
    input
        .split(|&b| b == b'\n')
        .map(|line| line.iter().map(|&b| b == b'#').collect())
        .collect()
}

#[aoc(day3, part1)]
pub fn part1(grid: &[Vec<bool>]) -> usize {
    let mut count = 0;
    for (r, row) in grid.iter().enumerate() {
        let trees: Vec<usize> = (0..row.len()).filter(|&c| row[c]).collect();
        for (i, &c1) in trees.iter().enumerate() {
            for &c2 in &trees[i + 1..] {
                let d = c2 - c1;
                if let Some(other) = grid.get(r + d)
                    && other.get(c1) == Some(&true)
                    && other.get(c2) == Some(&true)
                {
                    count += 1;
                }
            }
        }
    }
    count
}

#[aoc(day3, part2)]
pub fn part2(grid: &[Vec<bool>]) -> usize {
    let is_tree = |r: isize, c: isize| {
        r >= 0
            && c >= 0
            && grid
                .get(r as usize)
                .and_then(|row| row.get(c as usize))
                .copied()
                .unwrap_or(false)
    };
    let trees: Vec<(isize, isize)> = grid
        .iter()
        .enumerate()
        .flat_map(|(r, row)| {
            row.iter()
                .enumerate()
                .filter(|&(_, &tree)| tree)
                .map(move |(c, _)| (r as isize, c as isize))
        })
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
