use aoc_harness::{aoc, aoc_generator};
use nom::{IResult, Parser, bytes::complete::tag, combinator::map};

use crate::common::nom::{nom_i64, nom_lines, process_input};

/// A sensor and its closest beacon, as `(x, y)` points.
#[derive(Debug, PartialEq, Eq)]
pub struct SensorReport {
    sensor: (i64, i64),
    beacon: (i64, i64),
    distance: i64,
}

impl SensorReport {
    fn covers(&self, p: (i64, i64)) -> bool {
        manhattan_distance(p, self.sensor) <= self.distance
    }
}

fn parse_sensor_report(line: &str) -> IResult<&str, SensorReport> {
    map(
        (
            tag("Sensor at x="),
            nom_i64,
            tag(", y="),
            nom_i64,
            tag(": closest beacon is at x="),
            nom_i64,
            tag(", y="),
            nom_i64,
        ),
        |(_, sx, _, sy, _, bx, _, by)| SensorReport {
            sensor: (sx, sy),
            beacon: (bx, by),
            distance: manhattan_distance((sx, sy), (bx, by)),
        },
    )
    .parse(line)
}

#[aoc_generator(day15)]
pub fn generator(input: &str) -> Vec<SensorReport> {
    process_input(nom_lines(parse_sensor_report))(input)
}

fn manhattan_distance(a: (i64, i64), b: (i64, i64)) -> i64 {
    (a.0.abs_diff(b.0) + a.1.abs_diff(b.1)) as i64
}

#[aoc(day15, part1)]
pub fn part1(reports: &[SensorReport]) -> usize {
    let y = if reports.len() == 14 { 10 } else { 2000000 };

    count_row_exclusions(reports, y)
}

/// Counts the positions in row `y` that sensors cover, excluding known beacons.
fn count_row_exclusions(reports: &[SensorReport], y: i64) -> usize {
    let mut spans = reports
        .iter()
        .filter_map(|r| {
            let half_width = r.distance - r.sensor.1.abs_diff(y) as i64;
            (half_width >= 0).then_some((r.sensor.0 - half_width, r.sensor.0 + half_width))
        })
        .collect::<Vec<_>>();
    spans.sort_unstable();

    let mut covered = 0;
    let mut end = i64::MIN;
    for (lo, hi) in spans {
        let lo = lo.max(end + 1);
        if hi >= lo {
            covered += (hi - lo + 1) as usize;
            end = hi;
        }
    }

    // Each beacon lies inside its own sensor's span, so it was counted once.
    let mut beacons = reports
        .iter()
        .filter(|r| r.beacon.1 == y)
        .map(|r| r.beacon.0)
        .collect::<Vec<_>>();
    beacons.sort_unstable();
    beacons.dedup();

    covered - beacons.len()
}

#[aoc(day15, part2)]
pub fn part2(reports: &[SensorReport]) -> i64 {
    let max = if reports.len() == 14 { 20 } else { 4000000 };

    let (x, y) = find_gap(reports, max).expect("not found");

    x * 4000000 + y
}

fn uncovered(reports: &[SensorReport], p: (i64, i64), max: i64) -> bool {
    (0..=max).contains(&p.0) && (0..=max).contains(&p.1) && !reports.iter().any(|r| r.covers(p))
}

/// Finds the one position in `[0, max]²` that no sensor covers.
///
/// The gap lies just outside some sensors' ranges, so it usually sits where
/// an `x - y` diagonal of one sensor's outer border crosses an `x + y`
/// diagonal of another's. When the gap touches only one diagonal direction,
/// walking every border finds it.
fn find_gap(reports: &[SensorReport], max: i64) -> Option<(i64, i64)> {
    let border_lines = |line: fn((i64, i64)) -> i64| {
        let mut lines = reports
            .iter()
            .flat_map(|r| {
                let c = line(r.sensor);
                [c - r.distance - 1, c + r.distance + 1]
            })
            .collect::<Vec<_>>();
        lines.sort_unstable();
        lines.dedup();
        lines
    };
    let diffs = border_lines(|(x, y)| x - y);
    let sums = border_lines(|(x, y)| x + y);

    diffs
        .iter()
        .flat_map(|&d| sums.iter().map(move |&s| (d, s)))
        .filter(|(d, s)| (d + s) % 2 == 0)
        .map(|(d, s)| ((s + d) / 2, (s - d) / 2))
        .find(|&p| uncovered(reports, p, max))
        .or_else(|| {
            reports
                .iter()
                .flat_map(border)
                .find(|&p| uncovered(reports, p, max))
        })
}

/// The positions at distance `distance + 1` from the sensor.
fn border(r: &SensorReport) -> impl Iterator<Item = (i64, i64)> {
    let (sx, sy) = r.sensor;
    let reach = r.distance + 1;

    (0..reach).flat_map(move |i| {
        let j = reach - i;
        [
            (sx + i, sy + j),
            (sx + j, sy - i),
            (sx - i, sy - j),
            (sx - j, sy + i),
        ]
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r"Sensor at x=2, y=18: closest beacon is at x=-2, y=15
Sensor at x=9, y=16: closest beacon is at x=10, y=16
Sensor at x=13, y=2: closest beacon is at x=15, y=3
Sensor at x=12, y=14: closest beacon is at x=10, y=16
Sensor at x=10, y=20: closest beacon is at x=10, y=16
Sensor at x=14, y=17: closest beacon is at x=10, y=16
Sensor at x=8, y=7: closest beacon is at x=2, y=10
Sensor at x=2, y=0: closest beacon is at x=2, y=10
Sensor at x=0, y=11: closest beacon is at x=2, y=10
Sensor at x=20, y=14: closest beacon is at x=25, y=17
Sensor at x=17, y=20: closest beacon is at x=21, y=22
Sensor at x=16, y=7: closest beacon is at x=15, y=3
Sensor at x=14, y=3: closest beacon is at x=15, y=3
Sensor at x=20, y=1: closest beacon is at x=15, y=3";

    #[test]
    pub fn part1_test() {
        assert_eq!(part1(&generator(SAMPLE)), 26);
    }

    #[test]
    pub fn part2_test() {
        assert_eq!(part2(&generator(SAMPLE)), 56000011);
    }

    #[test]
    pub fn gap_on_box_edge_test() {
        // (0, 2) lies on one sensor's `x - y` border only, so no border
        // diagonals cross there.
        let reports = generator(
            "Sensor at x=2, y=1: closest beacon is at x=2, y=3
Sensor at x=0, y=-1: closest beacon is at x=0, y=0",
        );

        assert_eq!(find_gap(&reports, 2), Some((0, 2)));
    }

    mod regression {
        use super::*;

        const ANSWERS: (usize, i64) = (6275922, 11747175442119);

        #[test]
        pub fn test() {
            let raw = aoc_harness::input!(15);
            let input = raw.as_str();
            let output = generator(input);

            assert_eq!(part1(&output), ANSWERS.0);
            assert_eq!(part2(&output), ANSWERS.1);
        }
    }
}
