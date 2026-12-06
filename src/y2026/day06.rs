use aoc_harness::{aoc, aoc_generator};

/// The untangled lights: `grid[row][col]` is a light ID.
#[derive(Debug, PartialEq, Eq)]
pub struct Input {
    grid: Vec<Vec<usize>>,
}

#[aoc_generator(day6)]
pub fn generator(input: &str) -> Input {
    let neighbours = read_wires(input);
    let size = grid_size(&neighbours);
    let mut placed = vec![false; neighbours.len()];

    let mut grid = vec![top_row(&neighbours, &mut placed, size)];
    while grid.len() < size {
        let row = row_below(&neighbours, &mut placed, &grid[grid.len() - 1]);
        grid.push(row);
    }

    Input { grid }
}

fn read_wires(input: &str) -> Vec<Vec<usize>> {
    let mut neighbours: Vec<Vec<usize>> = Vec::new();

    for line in input.lines() {
        let (light, others) = line.split_once('-').expect("missing '-'");
        let light: usize = light.parse().expect("bad light ID");

        for other in others.split(',') {
            let other: usize = other.parse().expect("bad light ID");
            let needed = light.max(other) + 1;
            if neighbours.len() < needed {
                neighbours.resize_with(needed, Vec::new);
            }
            neighbours[light].push(other);
            neighbours[other].push(light);
        }
    }
    neighbours
}

fn grid_size(neighbours: &[Vec<usize>]) -> usize {
    let lights = neighbours.iter().filter(|n| !n.is_empty()).count();
    let size = lights.isqrt();
    assert_eq!(size * size, lights, "expected a square grid");
    size
}

fn find_corner(neighbours: &[Vec<usize>]) -> usize {
    (0..neighbours.len())
        .find(|&light| neighbours[light].len() == 2)
        .expect("no corner")
}

fn top_row(neighbours: &[Vec<usize>], placed: &mut [bool], size: usize) -> Vec<usize> {
    let corner = find_corner(neighbours);
    placed[corner] = true;
    let mut row = vec![corner];
    while row.len() < size {
        let last = row[row.len() - 1];
        // The light below `last` has four wires; the next border light has fewer.
        let next = *neighbours[last]
            .iter()
            .find(|&&n| !placed[n] && neighbours[n].len() < 4)
            .expect("border ends early");
        placed[next] = true;
        row.push(next);
    }
    row
}

fn row_below(neighbours: &[Vec<usize>], placed: &mut [bool], above: &[usize]) -> Vec<usize> {
    above
        .iter()
        .map(|&light| {
            // The lights above, left and right are already placed, so the
            // only unplaced neighbour is the one below.
            let below = *neighbours[light]
                .iter()
                .find(|&&n| !placed[n])
                .expect("no light below");
            placed[below] = true;
            below
        })
        .collect()
}

#[aoc(day6, part1)]
pub fn part1(input: &Input) -> usize {
    let middle = input.grid.len() / 2;
    input.grid[middle][middle]
}

fn find(grid: &[Vec<usize>], light: usize) -> (i64, i64) {
    for (r, row) in grid.iter().enumerate() {
        if let Some(c) = row.iter().position(|&l| l == light) {
            return (r as i64, c as i64);
        }
    }
    panic!("light {light} is not in the grid");
}

/// Coordinates of `target` once lights 1, 2 and 3 sit at `anchors`.
fn locate(input: &Input, anchors: [(i64, i64); 3], target: usize) -> String {
    let [one, two, three] = [1, 2, 3].map(|light| find(&input.grid, light));
    let target = find(&input.grid, target);

    // Try all eight ways to turn or flip the grid, at whatever spacing makes
    // light 2 land on its anchor, until light 3 lands on its anchor too.
    for swap in [false, true] {
        for flip_x in [1, -1] {
            for flip_y in [1, -1] {
                let turn = |(r, c): (i64, i64)| {
                    let (x, y) = if swap { (c, r) } else { (r, c) };
                    (x * flip_x, y * flip_y)
                };
                // Position relative to light 1, turned.
                let offset = |p: (i64, i64)| turn((p.0 - one.0, p.1 - one.1));
                let (dx, dy) = offset(two);
                let (ax, ay) = (anchors[1].0 - anchors[0].0, anchors[1].1 - anchors[0].1);
                let steps = dx.abs() + dy.abs();
                let distance = ax.abs() + ay.abs();
                if distance % steps != 0 {
                    continue;
                }
                let spacing = distance / steps;
                let position = |p: (i64, i64)| {
                    let (x, y) = offset(p);
                    (anchors[0].0 + spacing * x, anchors[0].1 + spacing * y)
                };

                if position(two) == anchors[1] && position(three) == anchors[2] {
                    let (x, y) = position(target);
                    return format!("{x},{y}");
                }
            }
        }
    }

    panic!("no orientation lines up lights 1, 2 and 3");
}

#[aoc(day6, part2)]
pub fn part2(input: &Input) -> String {
    locate(input, [(47, 30), (29, 59), (56, 35)], 2026)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    #[test]
    fn untangles_sample() {
        let input = generator(SAMPLE);

        // The layout may come out turned or flipped, but 6 is in the middle,
        // the corners are 2, 3, 4 and 7, and every wire joins neighbours.
        assert_eq!(input.grid[1][1], 6);
        let mut corners = [
            input.grid[0][0],
            input.grid[0][2],
            input.grid[2][0],
            input.grid[2][2],
        ];
        corners.sort_unstable();
        assert_eq!(corners, [2, 3, 4, 7]);
        for line in SAMPLE.lines() {
            let (light, others) = line.split_once('-').unwrap();
            let (r, c) = find(&input.grid, light.parse().unwrap());
            for other in others.split(',') {
                let (r2, c2) = find(&input.grid, other.parse().unwrap());
                assert_eq!((r - r2).abs() + (c - c2).abs(), 1, "{light}-{other}");
            }
        }
    }

    #[test]
    fn part1_test() {
        let input = generator(SAMPLE);

        assert_eq!(part1(&input), 6);
    }

    #[test]
    fn part1_five_by_five() {
        // Light at (r, c) gets ID (5r + c) * 7 % 25 + 1; 7 is coprime to 25,
        // so the IDs are a shuffle of 1..=25 and the centre (2, 2) is 10.
        let id = |r: usize, c: usize| (5 * r + c) * 7 % 25 + 1;
        let mut lines = Vec::new();
        for r in 0..5 {
            for c in 0..5 {
                let mut others = Vec::new();
                if c + 1 < 5 {
                    others.push(id(r, c + 1).to_string());
                }
                if r + 1 < 5 {
                    others.push(id(r + 1, c).to_string());
                }
                if !others.is_empty() {
                    lines.push(format!("{}-{}", id(r, c), others.join(",")));
                }
            }
        }
        let input = generator(&lines.join("\n"));

        assert_eq!(part1(&input), 10);
    }

    #[test]
    fn part2_test() {
        let input = generator(SAMPLE);

        assert_eq!(locate(&input, [(11, 20), (10, 22), (12, 20)], 7), "12,22");
    }

    #[test]
    fn part2_scaled_and_rotated() {
        // Picture row r, column c drawn at (100 + 2c, 50 - 2r): spacing 2 and a
        // quarter turn. Light 1 is at (1, 0), 2 at (0, 2), 3 at (2, 0), 7 at (2, 2).
        let input = generator(SAMPLE);

        assert_eq!(
            locate(&input, [(100, 48), (104, 50), (100, 46)], 7),
            "104,46"
        );
    }

    mod regression {
        use super::*;

        const ANSWERS: (usize, &str) = (1582, "45,38");

        #[test]
        fn test() {
            let raw = aoc_harness::input!(6);
            let input = generator(&raw);

            assert_eq!(part1(&input), ANSWERS.0);
            assert_eq!(part2(&input), ANSWERS.1);
        }
    }
}
