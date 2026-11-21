_default:
    @just -l

# Event year used when a recipe's --year option is omitted: aoc_lib!'s default_year in src/lib.rs.
default_year := `perl -0777 -ne 'if (/\bdefault_year\s*=\s*([0-9]{4})/) { print $1 } elsif (/\byears\s*=\s*\{\s*([0-9]{4})\s*=>/) { print $1 } elsif (/\byear\s*=\s*([0-9]{4})/) { print $1 }' src/lib.rs 2>/dev/null || true`

# Generate a day (default: the day after the year's latest source file) and add its README row.
[arg("year", long="year", short="y", help="Event year")]
[positional-arguments]
add-day day="" title="" year=default_year: _ensure-submodule-branches
    #!/usr/bin/env bash
    set -euo pipefail

    year='{{year}}'
    if [[ ! $year =~ ^[0-9]{4}$ ]]; then
        echo "Expected a four-digit year, got '$year'; pass --year YYYY or set default_year in src/lib.rs" >&2
        exit 1
    fi

    dir=src/y$year
    if [[ -f $dir/mod.rs ]]; then
        year_module=$dir/mod.rs
    elif [[ -f $dir.rs ]]; then
        year_module=$dir.rs
    else
        echo "Expected $dir/mod.rs; register y$year in aoc_lib! in src/lib.rs first" >&2
        exit 1
    fi

    marker="<!-- aoc:$year:insert-before -->"
    if ! grep -qF -- "$marker" README.md; then
        echo "README.md has no $marker line for the $year table" >&2
        exit 1
    fi

    day=${1:-}
    if [[ -z $day ]]; then
        for ((last = 25; last > 0; last--)); do
            printf -v padded '%02d' "$last"
            if [[ -f $dir/day$last.rs || -f $dir/day$padded.rs ]]; then
                break
            fi
        done
        day=$((last + 1))
    fi

    if [[ ! $day =~ ^[0-9]{1,2}$ ]] || (( 10#$day < 1 || 10#$day > 25 )); then
        echo "Expected a day from 1 to 25, got '$day'" >&2
        exit 1
    fi
    day=$((10#$day))
    printf -v module 'day%02d' "$day"
    for source in "$dir/$module.rs" "$dir/day$day.rs" "$dir/$module/mod.rs" "$dir/day$day/mod.rs"; do
        if [[ -f $source ]]; then
            echo "$source already exists" >&2
            exit 1
        fi
    done

    cargo aoc-harness generate --year "$year" --day "$day"
    if [[ ! -f $dir/$module.rs ]]; then
        echo "Expected aoc-harness to generate $dir/$module.rs" >&2
        exit 1
    fi

    gsed -Ei "s/^([[:blank:]]*)mod $module;/\1pub mod $module;/" "$year_module"

    title=${2:-Day $day}
    row="| $day | [$title](https://adventofcode.com/$year/day/$day) | [$module.rs]($dir/$module.rs) |"
    awk -v marker="$marker" -v row="$row" '$0 == marker { print row } { print }' README.md > README.md.tmp
    mv README.md.tmp README.md
    cargo fmt
    echo "Added $dir/$module.rs"

_ensure-submodule-branches:
    #!/bin/sh -eu
    git submodule foreach --quiet '
        set -eu
        git symbolic-ref -q HEAD >/dev/null && exit 0
        set -- $(git for-each-ref --points-at HEAD --format="%(refname:lstrip=2)" refs/heads/)
        if [ "$#" -eq 1 ]; then
            exec git switch -- "$1"
        fi

        if [ "$#" -gt 1 ]; then
            ref=refs/remotes/origin/HEAD
            git symbolic-ref -q "$ref" >/dev/null || git remote set-head origin --auto
            default=$(git symbolic-ref "$ref")
            for branch do
                if [ "$default" = "refs/remotes/origin/$branch" ]; then
                    exec git switch -- "$branch"
                fi
            done
        fi

        echo "Cannot choose a local branch pointing to HEAD in $displaypath" >&2
        exit 1
    '

# Commit and push new or changed puzzle inputs; succeeds without changes.
commit-input:
    #!/usr/bin/env bash
    set -euo pipefail
    cd input
    if [[ -z $(git status --porcelain) ]]; then
        echo "No input changes to commit"
        exit 0
    fi
    git add .
    git commit -m "$(git status --porcelain | sed 's/A /Add/')"
    git push

# Profile a day's solver for one part with Samply.
[arg("year", long="year", short="y", help="Event year")]
samply day part year=default_year:
    cargo aoc-harness profile --year {{year}} --day {{day}} --part {{part}} --family solver --profiler samply

# Profile a day's solver for one part with Linux perf.
[arg("year", long="year", short="y", help="Event year")]
perf day part year=default_year:
    cargo aoc-harness profile --year {{year}} --day {{day}} --part {{part}} --family solver --profiler perf

# Run a year's library tests, including regressions; a day number selects that day.
[arg("year", long="year", short="y", help="Event year")]
[positional-arguments]
test day="" year=default_year:
    #!/usr/bin/env bash
    set -euo pipefail

    year='{{year}}'
    if [[ ! $year =~ ^[0-9]{4}$ ]]; then
        echo "Expected a four-digit year, got '$year'; pass --year YYYY or set default_year in src/lib.rs" >&2
        exit 1
    fi

    filter="y$year::"
    day=${1:-}
    if [[ -n $day ]]; then
        if [[ ! $day =~ ^(day)?([0-9]{1,2})$ ]] || (( 10#${BASH_REMATCH[2]} < 1 || 10#${BASH_REMATCH[2]} > 25 )); then
            echo "Expected a day from 1 to 25, got '$day'" >&2
            exit 1
        fi
        printf -v filter 'y%s::day%02d::' "$year" "$((10#${BASH_REMATCH[2]}))"
    fi

    exec cargo test --lib --all-features -- "$filter"

# Rerun matching library tests when files change; a day number selects that day of the year.
[arg("year", long="year", short="y", help="Event year")]
[positional-arguments]
watch-test filter year=default_year:
    #!/usr/bin/env bash
    export AOC_TEST_FILTER="$1"
    if [[ $1 =~ ^(day)?([0-9]{1,2})$ ]]; then
        printf -v AOC_TEST_FILTER 'y%s::day%02d::' '{{year}}' "$((10#${BASH_REMATCH[2]}))"
    fi

    exec cargo watch -x 'test --lib -- --no-capture --test-threads=1 "$AOC_TEST_FILTER"'

# Wait for the next puzzle unlock, then download that day's input.
[arg("year", long="year", short="y", help="Event year")]
wait-get-input day year=default_year:
    caffeinate -disu sleep-progress -u "11:00:04pm" -p
    cargo aoc-harness input --year {{year}} --day {{day}}
    (cd input && git checkout main)
