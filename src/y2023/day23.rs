use aoc_harness::{aoc, aoc_generator};
use arrayvec::ArrayVec;
use pathfinding::matrix::{
    Matrix,
    directions::{self, DIRECTIONS_4},
};
use rayon::prelude::*;

#[aoc_generator(day23)]
pub fn generator(input: &str) -> Matrix<u8> {
    input.lines().map(|l| l.bytes()).collect()
}

fn get_direction(c: u8) -> (isize, isize) {
    match c {
        b'>' => directions::E,
        b'<' => directions::W,
        b'^' => directions::N,
        b'v' => directions::S,
        _ => panic!("unknown direction"),
    }
}

fn open_neighbors(p: (usize, usize), grid: &Matrix<u8>) -> ArrayVec<(usize, usize), 4> {
    let mut neighbors = ArrayVec::new();
    for d in DIRECTIONS_4 {
        if let Some(next_p) = grid.move_in_direction(p, d)
            && grid[next_p] != b'#'
        {
            neighbors.push(next_p);
        }
    }
    neighbors
}

/// Walk a corridor from `prev` through `cur` until it reaches a node.
/// Returns the node and the number of steps, or `None` for a dead end or an uphill slope.
fn follow<F>(
    grid: &Matrix<u8>,
    ids: &[usize],
    successors: &F,
    mut prev: (usize, usize),
    mut cur: (usize, usize),
) -> Option<(usize, usize)>
where
    F: Fn((usize, usize), &Matrix<u8>) -> ArrayVec<(usize, usize), 4>,
{
    let mut len = 1;
    while ids[grid.idx(cur)] == usize::MAX {
        let next = successors(cur, grid).into_iter().find(|&p| p != prev)?;
        (prev, cur) = (cur, next);
        len += 1;
    }
    Some((ids[grid.idx(cur)], len))
}

struct Graph {
    /// `(next, steps)` for each corridor leaving a node
    edges: Vec<ArrayVec<(usize, usize), 4>>,
    /// bitmask of the nodes each node leads to
    adj: Vec<u64>,
    /// whether `longest` should drop paths that can no longer reach the goal
    prune: bool,
}

impl Graph {
    /// Whether `goal` can be reached from `node` without entering a node in `seen`.
    fn reachable(&self, node: usize, goal: usize, seen: u64) -> bool {
        let mut visited = seen | 1 << node;
        let mut frontier = 1u64 << node;
        while frontier & (1 << goal) == 0 {
            if frontier == 0 {
                return false;
            }
            let mut next = 0;
            while frontier != 0 {
                next |= self.adj[frontier.trailing_zeros() as usize];
                frontier &= frontier - 1;
            }
            frontier = next & !visited;
            visited |= frontier;
        }
        true
    }

    /// Longest path from `node` to `goal` that visits no node in `seen` twice.
    fn longest(&self, node: usize, goal: usize, seen: u64) -> Option<usize> {
        if node == goal {
            return Some(0);
        }
        // cut off branches that have walled themselves off from the goal
        if self.prune && !self.reachable(node, goal, seen) {
            return None;
        }
        self.edges[node]
            .iter()
            .filter(|&&(next, _)| seen & (1 << next) == 0)
            .filter_map(|&(next, len)| Some(len + self.longest(next, goal, seen | 1 << next)?))
            .max()
    }

    /// Every `(node, seen, distance)` reached by walking `depth` edges from `node`
    /// without revisiting a node; paths that hit `goal` early stop there.
    fn frontier(
        &self,
        (node, seen, dist): (usize, u64, usize),
        goal: usize,
        depth: usize,
        out: &mut Vec<(usize, u64, usize)>,
    ) {
        if depth == 0 || node == goal {
            out.push((node, seen, dist));
            return;
        }
        for &(next, len) in &self.edges[node] {
            if seen & (1 << next) == 0 {
                let state = (next, seen | 1 << next, dist + len);
                self.frontier(state, goal, depth - 1, out);
            }
        }
    }
}

type Cell = (usize, usize);

/// Turn order for keeping one hand on the wall: try that side first, then straight, then
/// the other side, then back. Turns count clockwise quarter turns.
const RIGHT_HAND: [usize; 4] = [1, 0, 3, 2];
const LEFT_HAND: [usize; 4] = [3, 0, 1, 2];

/// The nodes passed, in order, while walking from `start` to `end` with one hand on
/// the wall. The start and end open onto the outside, so each hand traces one side
/// of the maze's outer edge.
fn wall_walk(
    grid: &Matrix<u8>,
    ids: &[usize],
    (start, end): (Cell, Cell),
    turns: [usize; 4],
) -> Option<Vec<usize>> {
    const CLOCKWISE: [(isize, isize); 4] =
        [directions::N, directions::E, directions::S, directions::W];
    let (mut p, mut heading) = (start, 2);
    let mut nodes = Vec::new();
    // each cell can be entered at most once per heading
    for _ in 0..4 * grid.len() {
        let id = ids[grid.idx(p)];
        if id != usize::MAX && nodes.last() != Some(&id) {
            nodes.push(id);
        }
        if p == end {
            return Some(nodes);
        }
        (p, heading) = turns.iter().map(|t| (heading + t) % 4).find_map(|h| {
            grid.move_in_direction(p, CLOCKWISE[h])
                .filter(|&next_p| grid[next_p] != b'#')
                .map(|next_p| (next_p, h))
        })?;
    }
    None
}

fn start(_: &Matrix<u8>) -> Cell {
    (0, 1)
}

fn end(grid: &Matrix<u8>) -> Cell {
    (grid.rows - 1, grid.columns - 2)
}

/// The junctions, plus the start and end, and each grid cell's node id (`usize::MAX` if none).
fn find_nodes(grid: &Matrix<u8>) -> (Vec<Cell>, Vec<usize>) {
    let (start, end) = (start(grid), end(grid));
    let mut ids = vec![usize::MAX; grid.len()];
    let mut nodes = Vec::with_capacity(36);
    for p in grid.keys() {
        if grid[p] != b'#' && (p == start || p == end || open_neighbors(p, grid).len() > 2) {
            ids[grid.idx(p)] = nodes.len();
            nodes.push(p);
        }
    }
    assert!(nodes.len() <= 64, "too many junctions for a u64 bitmask");
    (nodes, ids)
}

/// `split_depth` > 0 searches the subtrees that many edges from the start in parallel.
fn solve<F>(grid: &Matrix<u8>, successors: F, split_depth: usize) -> usize
where
    F: Fn((usize, usize), &Matrix<u8>) -> ArrayVec<(usize, usize), 4>,
{
    let (start, end) = (start(grid), end(grid));
    let (nodes, ids) = find_nodes(grid);

    // corridors become weighted edges
    let mut edges: Vec<ArrayVec<_, 4>> = nodes
        .iter()
        .map(|&p| {
            successors(p, grid)
                .into_iter()
                .filter_map(|next_p| follow(grid, &ids, &successors, p, next_p))
                .collect()
        })
        .collect();

    let sides = [RIGHT_HAND, LEFT_HAND].map(|turns| wall_walk(grid, &ids, (start, end), turns));

    // if only one node leads to the end, any path reaching it must go straight to the end
    let (start, end) = (ids[grid.idx(start)], ids[grid.idx(end)]);
    let into_end: ArrayVec<_, 4> = edges
        .iter()
        .enumerate()
        .flat_map(|(n, e)| {
            e.iter()
                .filter(|&&(to, _)| to == end)
                .map(move |&(_, len)| (n, len))
        })
        .take(2)
        .collect();
    let (goal, tail) = match into_end[..] {
        [(n, len)] => (n, len),
        _ => (end, 0),
    };

    // Each side of the outer edge runs from the start's junction to the end's. A path that
    // steps back to an earlier junction on a side closes off a pocket that the end lies
    // outside of, so it can never finish: drop every edge back along a side.
    let mut one_way_sides = 0;
    for side in sides.iter().flatten() {
        let side = &side[1..side.len() - 1];
        let mut order = vec![usize::MAX; edges.len()];
        // a junction on a side twice means the outer edge touches itself; leave that side be
        if side
            .iter()
            .enumerate()
            .all(|(i, &n)| std::mem::replace(&mut order[n], i) == usize::MAX)
        {
            for &n in side {
                edges[n]
                    .retain(|&mut (next, _)| order[next] == usize::MAX || order[next] > order[n]);
            }
            one_way_sides += 1;
        }
    }

    let adj = edges
        .iter()
        .map(|e| e.iter().fold(0, |mask, &(next, _)| mask | 1 << next))
        .collect();
    let graph = Graph {
        edges,
        adj,
        // with both sides one-way, checking reachability costs more than it saves
        prune: one_way_sides < 2,
    };

    if split_depth == 0 {
        return graph.longest(start, goal, 1 << start).unwrap() + tail;
    }

    // split the search into independent subtrees
    let mut states = Vec::new();
    graph.frontier((start, 1 << start, 0), goal, split_depth, &mut states);
    states
        .par_iter()
        .filter_map(|&(node, seen, dist)| Some(dist + graph.longest(node, goal, seen)?))
        .max()
        .unwrap()
        + tail
}

#[aoc(day23, part1)]
pub fn part1(inputs: &Matrix<u8>) -> usize {
    solve(
        inputs,
        |p, grid| match grid[p] {
            d @ (b'>' | b'<' | b'^' | b'v') => grid
                .move_in_direction(p, get_direction(d))
                .filter(|&next_p| grid[next_p] != b'#')
                .into_iter()
                .collect(),
            _ => open_neighbors(p, grid),
        },
        0,
    )
}

#[aoc(day23, part2)]
pub fn part2(inputs: &Matrix<u8>) -> usize {
    solve(inputs, open_neighbors, 12)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r"#.#####################
#.......#########...###
#######.#########.#.###
###.....#.>.>.###.#.###
###v#####.#v#.###.#.###
###.>...#.#.#.....#...#
###v###.#.#.#########.#
###...#.#.#.......#...#
#####.#.#.#######.#.###
#.....#.#.#.......#...#
#.#####.#.#.#########v#
#.#...#...#...###...>.#
#.#.#v#######v###.###v#
#...#.>.#...>.>.#.###.#
#####v#.#.###v#.#.###.#
#.....#...#...#.#.#...#
#.#########.###.#.#.###
#...###...#...#...#.###
###.###.#.###v#####v###
#...#...#.#.>.>.#.>.###
#.###.###.#.###.#.#v###
#.....###...###...#...#
#####################.#";

    #[test]
    pub fn input_test() {
        println!("{:?}", generator(SAMPLE));

        // assert_eq!(generator(SAMPLE), Object());
    }

    #[test]
    pub fn wall_walk_test() {
        let grid = generator(SAMPLE);
        let (nodes, ids) = find_nodes(&grid);
        let walk = |turns| {
            wall_walk(&grid, &ids, (start(&grid), end(&grid)), turns)
                .unwrap()
                .into_iter()
                .map(|n| nodes[n])
                .collect::<Vec<_>>()
        };
        // right hand down the left side, left hand along the top; (13, 13) is inside
        assert_eq!(
            walk(RIGHT_HAND),
            [(0, 1), (5, 3), (13, 5), (19, 13), (19, 19), (22, 21)]
        );
        assert_eq!(
            walk(LEFT_HAND),
            [(0, 1), (5, 3), (3, 11), (11, 21), (19, 19), (22, 21)]
        );
    }

    #[test]
    pub fn part1_test() {
        assert_eq!(part1(&generator(SAMPLE)), 94);
    }

    #[test]
    pub fn part2_test() {
        assert_eq!(part2(&generator(SAMPLE)), 154);
    }

    mod regression {
        use super::*;

        const ANSWERS: (usize, usize) = (2010, 6318);

        #[test]
        pub fn test() {
            let raw = aoc_harness::input!(23);
            let input = raw.as_str();
            let output = generator(input);

            assert_eq!(part1(&output), ANSWERS.0);
            assert_eq!(part2(&output), ANSWERS.1);
        }
    }
}
