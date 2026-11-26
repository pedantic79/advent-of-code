use aoc_harness::{aoc, aoc_generator};
use itertools::{Either, Itertools};
use rustc_hash::{FxBuildHasher, FxHashMap as HashMap};

type C = i32;
type Point = [C; 3];
type Rotation = [(usize, C); 3];

/// Beacon pairs two overlapping scanners must share: 12 common beacons, choose 2.
const MIN_SHARED_PAIRS: usize = 12 * 11 / 2;

/// The 24 proper rotations, each mapping output axis `k` to `p[r[k].0] * r[k].1`.
const ROTATIONS: [Rotation; 24] = rotations();

const fn sign(bits: usize, bit: usize) -> C {
    if bits & (1 << bit) == 0 { 1 } else { -1 }
}

const fn rotations() -> [Rotation; 24] {
    // Axis permutations with their parity; a proper rotation's sign product equals it.
    const PERMUTATIONS: [([usize; 3], C); 6] = [
        ([0, 1, 2], 1),
        ([1, 2, 0], 1),
        ([2, 0, 1], 1),
        ([0, 2, 1], -1),
        ([2, 1, 0], -1),
        ([1, 0, 2], -1),
    ];

    // `for` loops and iterators are not allowed in a `const fn`, so these
    // loops count by hand. Building the table at compile time measured about
    // 1 µs (5-7%) faster per solver than rebuilding it with iterators.
    let mut out = [[(0, 0); 3]; 24];
    let mut n = 0;
    let mut p = 0;
    while p < PERMUTATIONS.len() {
        let (axes, parity) = PERMUTATIONS[p];
        let mut s = 0;
        while s < 8 {
            if sign(s, 0) * sign(s, 1) * sign(s, 2) == parity {
                out[n] = [
                    (axes[0], sign(s, 0)),
                    (axes[1], sign(s, 1)),
                    (axes[2], sign(s, 2)),
                ];
                n += 1;
            }
            s += 1;
        }
        p += 1;
    }
    out
}

fn rotate(p: Point, r: &Rotation) -> Point {
    r.map(|(axis, sign)| p[axis] * sign)
}

fn add(a: Point, b: Point) -> Point {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn sub(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn manhattan(a: Point, b: Point) -> C {
    sub(a, b).iter().map(|c| c.abs()).sum()
}

/// A rotation-invariant fingerprint of the vector between two beacons: its
/// squared length and its smallest and largest absolute components. The
/// fields are exact for components below 2048 (beacons lie within 1000 of a
/// scanner); larger ones only add collisions, which `locate` rejects.
fn pair_key(d: Point) -> u64 {
    let [x, y, z] = d.map(|c| u64::from(c.unsigned_abs()));
    let (lo, hi) = (x.min(y).min(z), x.max(y).max(z));
    ((x * x + y * y + z * z) << 22) | (lo << 11) | hi
}

/// Parses `x,y,z`.
fn parse_point(line: &str) -> Option<Point> {
    let mut fields = line.as_bytes().split(|&b| b == b',');
    let mut out = [0; 3];
    for v in &mut out {
        let field = fields.next()?;
        let (negative, digits) = match field {
            [b'-', rest @ ..] => (true, rest),
            _ => (false, field),
        };
        if digits.is_empty() {
            return None;
        }
        let mut x: C = 0;
        for &d in digits {
            if !d.is_ascii_digit() {
                return None;
            }
            x = x.checked_mul(10)?.checked_add(C::from(d - b'0'))?;
        }
        *v = if negative { -x } else { x };
    }
    fields.next().is_none().then_some(out)
}

/// Two beacons of one scanner, by index.
type Pair = (u8, u8);

/// Scanner pair `(a, b)`, `a < b`, and their beacon pairs with matching
/// fingerprints, as `(pair in a, pair in b)`.
type Candidate = (usize, usize, Vec<(Pair, Pair)>);

pub struct Scanners {
    beacons: Vec<Vec<Point>>,
    /// Scanner pairs sharing enough fingerprints to possibly overlap.
    candidates: Vec<Candidate>,
}

#[aoc_generator(day19)]
pub fn generator(input: &str) -> Option<Scanners> {
    let mut beacons: Vec<Vec<Point>> = Vec::new();
    for line in input.lines() {
        if line.starts_with("---") {
            beacons.push(Vec::new());
        } else if !line.is_empty() {
            beacons.last_mut()?.push(parse_point(line)?);
        }
    }
    if beacons.iter().any(|b| b.len() > 1 << u8::BITS) {
        return None;
    }
    let n = beacons.len();

    // Group beacon pairs by fingerprint: `heads` holds the latest pair with
    // each key, and each pair links to the previous one with its key, so a
    // new pair can record a match with every earlier pair sharing its key.
    let total = beacons.iter().map(|b| b.len() * b.len() / 2).sum();
    let mut heads = HashMap::with_capacity_and_hasher(total, FxBuildHasher);
    let mut pairs: Vec<(usize, Pair, Option<u32>)> = Vec::with_capacity(total);
    let mut matches = vec![Vec::new(); n * n];

    for (s, scanner) in beacons.iter().enumerate() {
        for (j, &q) in scanner.iter().enumerate() {
            for (i, &p) in scanner[..j].iter().enumerate() {
                let pair = (i as u8, j as u8);
                let id = u32::try_from(pairs.len()).ok()?;
                let mut prev = heads.insert(pair_key(sub(q, p)), id);
                pairs.push((s, pair, prev));

                while let Some(k) = prev {
                    let (t, other, next) = pairs[k as usize];
                    if t != s {
                        matches[t * n + s].push((other, pair));
                    }
                    prev = next;
                }
            }
        }
    }

    let candidates = matches
        .into_iter()
        .enumerate()
        .filter(|(_, m)| m.len() >= MIN_SHARED_PAIRS)
        .map(|(k, m)| (k / n, k % n, m))
        .collect();

    Some(Scanners {
        beacons,
        candidates,
    })
}

/// Finds the rotation and offset placing `beacons` so that at least 12 of
/// them coincide with `known`, trying the given matching beacon pairs (in
/// `known`, in `beacons`).
fn locate(
    known: &[Point],
    beacons: &[Point],
    mut matches: impl Iterator<Item = (Pair, Pair)>,
) -> Option<(&'static Rotation, Point)> {
    matches.find_map(|((ai, aj), (bi, bj))| {
        let (pi, pj) = (known[ai as usize], known[aj as usize]);
        let (bi, bj) = (beacons[bi as usize], beacons[bj as usize]);
        let (da, db) = (sub(pj, pi), sub(bj, bi));
        let neg_da = da.map(|c| -c);

        ROTATIONS.iter().find_map(|r| {
            let rb = rotate(db, r);
            // Fingerprints are symmetric, so `bi` may match either end.
            let anchor = if rb == da {
                pi
            } else if rb == neg_da {
                pj
            } else {
                return None;
            };
            let offset = sub(anchor, rotate(bi, r));
            let common = beacons
                .iter()
                .filter(|&&b| known.contains(&add(rotate(b, r), offset)))
                .take(12)
                .count();

            (common == 12).then_some((r, offset))
        })
    })
}

/// Places every scanner relative to scanner 0, returning each scanner's
/// position and its beacons in scanner 0's coordinates.
fn align(scanners: &Scanners) -> Option<(Vec<Point>, Vec<Vec<Point>>)> {
    let n = scanners.beacons.len();
    let mut positions = vec![None; n];
    let mut placed = vec![Vec::new(); n];
    positions[0] = Some([0; 3]);
    placed[0].clone_from(scanners.beacons.first()?);
    let mut stack = vec![0];

    while let Some(a) = stack.pop() {
        for (x, y, matches) in &scanners.candidates {
            let (b, matches) = if *x == a {
                (*y, Either::Left(matches.iter().copied()))
            } else if *y == a {
                (*x, Either::Right(matches.iter().map(|&(p, q)| (q, p))))
            } else {
                continue;
            };
            if positions[b].is_some() {
                continue;
            }
            let beacons = &scanners.beacons[b];
            if let Some((r, offset)) = locate(&placed[a], beacons, matches) {
                positions[b] = Some(offset);
                placed[b] = beacons.iter().map(|&p| add(rotate(p, r), offset)).collect();
                stack.push(b);
            }
        }
    }

    Some((positions.into_iter().collect::<Option<_>>()?, placed))
}

#[aoc(day19, part1)]
pub fn part1(scanners: &Scanners) -> Option<usize> {
    let (_, placed) = align(scanners)?;
    let mut beacons = placed.concat();
    beacons.sort_unstable();
    beacons.dedup();

    Some(beacons.len())
}

#[aoc(day19, part2)]
pub fn part2(scanners: &Scanners) -> Option<C> {
    let (positions, _) = align(scanners)?;

    positions
        .iter()
        .array_combinations()
        .map(|[&a, &b]| manhattan(a, b))
        .max()
}

#[cfg(test)]
mod tests {

    use super::*;

    mod input {
        pub const SAMPLE: &str = r"--- scanner 0 ---
404,-588,-901
528,-643,409
-838,591,734
390,-675,-793
-537,-823,-458
-485,-357,347
-345,-311,381
-661,-816,-575
-876,649,763
-618,-824,-621
553,345,-567
474,580,667
-447,-329,318
-584,868,-557
544,-627,-890
564,392,-477
455,729,728
-892,524,684
-689,845,-530
423,-701,434
7,-33,-71
630,319,-379
443,580,662
-789,900,-551
459,-707,401

--- scanner 1 ---
686,422,578
605,423,415
515,917,-361
-336,658,858
95,138,22
-476,619,847
-340,-569,-846
567,-361,727
-460,603,-452
669,-402,600
729,430,532
-500,-761,534
-322,571,750
-466,-666,-811
-429,-592,574
-355,545,-477
703,-491,-529
-328,-685,520
413,935,-424
-391,539,-444
586,-435,557
-364,-763,-893
807,-499,-711
755,-354,-619
553,889,-390

--- scanner 2 ---
649,640,665
682,-795,504
-784,533,-524
-644,584,-595
-588,-843,648
-30,6,44
-674,560,763
500,723,-460
609,671,-379
-555,-800,653
-675,-892,-343
697,-426,-610
578,704,681
493,664,-388
-671,-858,530
-667,343,800
571,-461,-707
-138,-166,112
-889,563,-600
646,-828,498
640,759,510
-630,509,768
-681,-892,-333
673,-379,-804
-742,-814,-386
577,-820,562

--- scanner 3 ---
-589,542,597
605,-692,669
-500,565,-823
-660,373,557
-458,-679,-417
-488,449,543
-626,468,-788
338,-750,-386
528,-832,-391
562,-778,733
-938,-730,414
543,643,-506
-524,371,-870
407,773,750
-104,29,83
378,-903,-323
-778,-728,485
426,699,580
-438,-605,-362
-469,-447,-387
509,732,623
647,635,-688
-868,-804,481
614,-800,639
595,780,-596

--- scanner 4 ---
727,592,562
-293,-554,779
441,611,-461
-714,465,-776
-743,427,-804
-660,-479,-426
832,-632,460
927,-485,-438
408,393,-506
466,436,-512
110,16,151
-258,-428,682
-393,719,612
-211,-452,876
808,-476,-593
-575,615,604
-485,667,467
-680,325,-822
-627,-443,-432
872,-547,-609
833,512,582
807,604,487
839,-516,451
891,-625,532
-652,-548,-490
30,-46,-14";
    }

    #[test]
    pub fn test_rotations() {
        let p = [1, 2, 3];
        let images: Vec<_> = ROTATIONS
            .iter()
            .map(|r| rotate(p, r))
            .sorted()
            .dedup()
            .collect();
        assert_eq!(images.len(), 24);
        assert!(images.contains(&p));
    }

    #[test]
    pub fn test_positions() {
        let (positions, _) = align(&generator(input::SAMPLE).unwrap()).unwrap();
        assert_eq!(
            positions,
            [
                [0, 0, 0],
                [68, -1246, -43],
                [1105, -1205, 1229],
                [-92, -2380, -20],
                [-20, -1133, 1061],
            ]
        );
    }

    #[test]
    pub fn test1() {
        assert_eq!(part1(&generator(input::SAMPLE).unwrap()), Some(79));
    }

    #[test]
    pub fn test2() {
        assert_eq!(part2(&generator(input::SAMPLE).unwrap()), Some(3621));
    }

    mod regression {
        use super::*;

        const ANSWERS: (usize, C) = (465, 12149);

        #[test]
        pub fn test() {
            let raw = aoc_harness::input!(19);
            let input = raw.as_str();
            let output = generator(input).unwrap();

            assert_eq!(part1(&output), Some(ANSWERS.0));
            assert_eq!(part2(&output), Some(ANSWERS.1));
        }
    }
}
