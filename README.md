# Advent of Code - Rust

Rust solutions using [aoc-harness](https://github.com/pedantic79/aoc-harness).
Each event year is a module under `src/yYYYY/`, and shared utilities live in
[`src/common`](src/common). Puzzle inputs are in a private repository mounted at
`input/`.

## Years

- [2026](#y2026)

<a id="y2026"></a>
<details open>
<summary><strong>2026</strong></summary>

| Day | Puzzle | Solution |
| --- | --- | --- |
<!-- aoc:2026:insert-before -->

</details>

## Usage

Requires Rust 1.94 or newer. Run `cargo test --locked --all-features` to test the
solutions and shared utilities.

Install the runner with `cargo install aoc-harness-cli --version 0.6.1 --locked`.
Run these commands from this directory.

```sh
cargo aoc-harness run --all-days
cargo aoc-harness run --day 1 --part 2
cargo aoc-harness run --year 2026 --all-days --all-solutions --format json
cargo aoc-harness bench --day 1 --family generator,solver --smoke
cargo aoc-harness bench --all-days --family full-run --sample-size 10
cargo aoc-harness bench --day 1 --save-baseline before
cargo aoc-harness bench --day 1 --baseline before
cargo aoc-harness profile --day 1 --part 2
cargo aoc-harness list
```

Commands use `default_year` from `aoc_lib!` in `src/lib.rs` unless `--year`
selects another registered year. Without a day selection, the harness runs the
latest registered day. `--all-solutions` checks that variants of each part
agree. A benchmark smoke run executes each selected workload once. To compare
solver timings, save a baseline before an edit and compare against it
afterward. Use `--family full-run` to time all selected days together or
`--family end-to-end` to time parsing and solving for each solution separately.

Inputs are read from `input/YYYY/dayN.txt`. Use `--input PATH` with a single day
to override the input. To download missing inputs, configure the session token
in `~/.adventofcode.session` (`bin/set-aoc-credentials.sh` writes it) and run
`cargo aoc-harness input --all`.

Regression tests use `aoc_harness::input!(year, day)` to read the local input at
test time. Like the runner, it accepts zero-padded filenames as a fallback and
strips trailing newlines. Run `just watch-test 08` to rerun a day's library
tests on file changes, or pass a test-name filter such as
`just watch-test regression`.

`just add-day N "Puzzle Title"` uses the harness to generate a zero-padded source
file such as `src/y2026/day02.rs` from [the package template](templates/day.rs),
makes the module public, and adds a row to the year's table above. Omit the title
to use `Day N` until the puzzle's title is known, and omit `N` to add the day
after the latest source file. Recipes that work on one year use `default_year`
unless given `--year` (or `-y`), as in `just add-day 3 --year 2019`; run
`just --list` to see which. To preview the underlying harness changes, run
`cargo aoc-harness generate --day N --dry-run`.

### Adding a year

1. Create `src/yYYYY/mod.rs` (it can start with only a doc comment) and add
   `pub mod yYYYY;` to `src/lib.rs`.
2. Add `YYYY => yYYYY` to `years` in `aoc_lib!` and move `default_year` to it.
3. Add the year to the top of the index above, add its `<details open>` section
   above the previous year with an `<!-- aoc:YYYY:insert-before -->` line after
   its table, and remove `open` from the previous year's section.
4. Run `just add-day 1 "Puzzle Title"`.

See:

- [Advent of Code](https://adventofcode.com/)
- [aoc-harness](https://github.com/pedantic79/aoc-harness) and its
  [multi-year migration guide](https://github.com/pedantic79/aoc-harness/blob/main/docs/multi-year-migration.md)
