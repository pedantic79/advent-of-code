use aoc_harness::aoc;

/// Number of wires the puzzle cuts.
const CUT: usize = 3;

/// Undirected graph in compressed adjacency form. Each wire `e` is the pair
/// of arcs `2e` and `2e + 1`, so an arc's reverse is `arc ^ 1`.
struct Graph {
    /// Adjacency of node `u` is `arcs[offsets[u]..offsets[u + 1]]`.
    offsets: Vec<u32>,
    arcs: Vec<u32>,
    /// Node each arc points to.
    heads: Vec<u32>,
}

impl Graph {
    /// Reads lines of the form `abc: def ghi`, where every name is three
    /// lowercase letters.
    fn parse(input: &[u8]) -> Self {
        // Dense ID of each name seen so far, indexed by its base-26 value.
        let mut ids = vec![u16::MAX; 26 * 26 * 26];
        // Number of wires at each node, by ID.
        let mut degrees = Vec::new();
        let mut id = |name: &[u8]| {
            let key = name
                .iter()
                .fold(0, |key, &b| key * 26 + usize::from(b - b'a'));
            if ids[key] == u16::MAX {
                ids[key] = degrees.len() as u16;
                degrees.push(0);
            }
            let id = ids[key];
            degrees[usize::from(id)] += 1;
            u32::from(id)
        };

        // Every name takes at least four bytes, so there are at most half as
        // many arcs as bytes.
        let mut heads = Vec::with_capacity(input.len() / 2);
        let mut pos = 0;
        while pos + 3 <= input.len() {
            let from = &input[pos..pos + 3];
            pos += 5;
            loop {
                heads.extend([id(&input[pos..pos + 3]), id(from)]);
                pos += 4;
                if input.get(pos - 1) != Some(&b' ') {
                    break;
                }
            }
        }

        // Prefix sums give each node's end in `arcs`; placing each arc moves
        // its tail's end back, which leaves every node's start.
        let mut end = 0;
        let mut offsets: Vec<u32> = degrees
            .iter()
            .map(|&degree| {
                end += degree;
                end
            })
            .collect();
        offsets.push(end);
        let mut arcs = vec![0; heads.len()];
        for arc in 0..heads.len() {
            let tail = heads[arc ^ 1] as usize;
            offsets[tail] -= 1;
            arcs[offsets[tail] as usize] = arc as u32;
        }

        Self {
            offsets,
            arcs,
            heads,
        }
    }

    fn node_count(&self) -> usize {
        self.offsets.len() - 1
    }

    fn neighbors(&self, u: usize) -> &[u32] {
        &self.arcs[self.offsets[u] as usize..self.offsets[u + 1] as usize]
    }
}

/// Unit-capacity max-flow search from a fixed source, reusing its buffers
/// across sinks and augmenting paths.
struct Flow<'a> {
    graph: &'a Graph,
    /// Remaining capacity of each arc.
    capacity: Vec<u8>,
    /// Arc that first reached each node in the current search.
    parent: Vec<u32>,
    /// Search in which each node was last reached.
    seen: Vec<u32>,
    search: u32,
    queue: Vec<u32>,
}

impl<'a> Flow<'a> {
    fn new(graph: &'a Graph) -> Self {
        let nodes = graph.node_count();
        Self {
            graph,
            capacity: vec![1; graph.heads.len()],
            parent: vec![0; nodes],
            seen: vec![0; nodes],
            search: 0,
            queue: Vec::with_capacity(nodes),
        }
    }

    /// Breadth-first search over arcs with remaining capacity. Stops when
    /// `sink` is reached and returns whether it was. The queue then holds the
    /// nodes reached; if `sink` was not reached, that is every one of them.
    fn search(&mut self, source: usize, sink: Option<usize>) -> bool {
        self.search += 1;
        self.queue.clear();
        self.queue.push(source as u32);
        self.seen[source] = self.search;
        let mut head = 0;
        while let Some(&u) = self.queue.get(head) {
            head += 1;
            for &arc in self.graph.neighbors(u as usize) {
                let v = self.graph.heads[arc as usize] as usize;
                if self.capacity[arc as usize] == 0 || self.seen[v] == self.search {
                    continue;
                }
                self.seen[v] = self.search;
                self.parent[v] = arc;
                self.queue.push(v as u32);
                if Some(v) == sink {
                    return true;
                }
            }
        }
        false
    }

    /// Size of the source's side of a cut of at most `CUT` wires that
    /// separates `sink`, or `None` when more wires join the two.
    fn source_side(&mut self, source: usize, sink: usize) -> Option<usize> {
        self.capacity.fill(1);
        for _ in 0..CUT {
            if !self.search(source, Some(sink)) {
                return Some(self.queue.len());
            }
            let mut v = sink;
            while v != source {
                let arc = self.parent[v] as usize;
                self.capacity[arc] -= 1;
                self.capacity[arc ^ 1] += 1;
                v = self.graph.heads[arc ^ 1] as usize;
            }
        }
        (!self.search(source, Some(sink))).then_some(self.queue.len())
    }
}

#[aoc(day25, part1)]
pub fn part1(input: &[u8]) -> Option<usize> {
    let graph = Graph::parse(input);
    let mut flow = Flow::new(&graph);

    // The node found last from the source is likely across the cut, so try
    // sinks from farthest to nearest.
    flow.search(0, None);
    let sinks: Vec<_> = flow.queue.iter().rev().map(|&u| u as usize).collect();
    let nodes = graph.node_count();
    sinks[..sinks.len() - 1]
        .iter()
        .find_map(|&sink| flow.source_side(0, sink))
        .map(|side| side * (nodes - side))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r"jqt: rhn xhk nvd
rsh: frs pzl lsr
xhk: hfx
cmg: qnr nvd lhk bvb
rhn: xhk bvb hfx
bvb: xhk hfx
pzl: lsr hfx nvd
qnr: nvd
ntq: jqt hfx bvb xhk
nvd: lhk
lsr: lhk
rzs: qnr cmg lsr rsh
frs: qnr lhk lsr";

    #[test]
    pub fn part1_test() {
        assert_eq!(part1(SAMPLE.as_bytes()), Some(54));
    }

    /// The source's side is four layers of 4-cliques, each fully joined to
    /// the next, and three wires join its first layer to a 5-clique. The
    /// farthest node from the source is then on the source's side, so the
    /// first sink tried fails and the search must move on.
    #[test]
    pub fn part1_retries_sink_on_source_side_test() {
        let name = |side: u8, i: usize, j: usize| {
            String::from_utf8(vec![side, b'a' + i as u8, b'a' + j as u8]).unwrap()
        };
        let mut lines = Vec::new();
        for i in 0..4 {
            for j in 0..4 {
                for k in j + 1..4 {
                    lines.push(format!("{}: {}", name(b'a', i, j), name(b'a', i, k)));
                }
                if i < 3 {
                    for k in 0..4 {
                        lines.push(format!("{}: {}", name(b'a', i, j), name(b'a', i + 1, k)));
                    }
                }
            }
        }
        for j in 0..5 {
            for k in j + 1..5 {
                lines.push(format!("{}: {}", name(b'b', 0, j), name(b'b', 0, k)));
            }
        }
        for j in 0..3 {
            lines.push(format!("{}: {}", name(b'a', 0, j), name(b'b', 0, j)));
        }
        assert_eq!(part1(lines.join("\n").as_bytes()), Some(16 * 5));
    }

    mod regression {
        use super::*;

        const ANSWERS: (usize, usize) = (552695, 0);

        #[test]
        pub fn test() {
            let raw = aoc_harness::input!(25);
            let input = raw.as_bytes();
            assert_eq!(part1(input), Some(ANSWERS.0));
        }
    }
}
