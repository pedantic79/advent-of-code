_default:
    @just -l

# Event year used when a recipe's --year option is omitted: aoc_lib!'s default_year in src/lib.rs.
default_year := `perl -0777 -ne 'if (/\bdefault_year\s*=\s*([0-9]{4})/) { print $1 } elsif (/\byears\s*=\s*\{\s*([0-9]{4})\s*=>/) { print $1 } elsif (/\byear\s*=\s*([0-9]{4})/) { print $1 }' src/lib.rs 2>/dev/null || true`

# Generate a day (default: the next one), adding its README row if the puzzle has unlocked.
[group("-y/--year YYYY picks the year")]
[arg("year", long="year", short="y", pattern="[0-9]{4}", help="Event year")]
[arg("day", pattern="((day)?(0?[1-9]|1[0-9]|2[0-5]))?", help="Day from 1 to 25, as 8, 08, day8, or day08")]
[positional-arguments]
add-day day="" year=default_year: _ensure-submodule-branches
    #!/usr/bin/env bash
    set -euo pipefail

    year='{{year}}'

    dir=src/y$year
    if [[ -f $dir/mod.rs ]]; then
        year_module=$dir/mod.rs
    elif [[ -f $dir.rs ]]; then
        year_module=$dir.rs
    else
        echo "Expected $dir/mod.rs; register y$year in aoc_lib! in src/lib.rs first" >&2
        exit 1
    fi

    day=${1:-}
    day=${day#day}
    if [[ -z $day ]]; then
        for ((last = 25; last > 0; last--)); do
            printf -v padded '%02d' "$last"
            if [[ -f $dir/day$last.rs || -f $dir/day$padded.rs ]]; then
                break
            fi
        done
        if (( last == 25 )); then
            echo "$dir already has all 25 days" >&2
            exit 1
        fi
        day=$((last + 1))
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
    cargo fmt -- --config group_imports=StdExternalCrate,imports_granularity=Crate
    echo "Added $dir/$module.rs"

    # Puzzles unlock at midnight EST (05:00 UTC); until then the title is unknown.
    unlock=$(perl -MTime::Local -e 'print timegm(0, 0, 5, $ARGV[1], 11, $ARGV[0])' "$year" "$day")
    if (( $(date +%s) < unlock )); then
        echo "Run just readme-day $day after the puzzle unlocks to add its README row"
    elif ! '{{just_executable()}}' --justfile '{{justfile()}}' readme-day "$day" --year "$year"; then
        echo "Run just readme-day $day [title] to add its README row" >&2
    fi

# Add a solved day's README row (default: the year's latest source file), fetching the puzzle title unless given.
[group("-y/--year YYYY picks the year")]
[arg("year", long="year", short="y", pattern="[0-9]{4}", help="Event year")]
[arg("day", pattern="((day)?(0?[1-9]|1[0-9]|2[0-5]))?", help="Day from 1 to 25, as 8, 08, day8, or day08")]
[arg("title", help="Puzzle title; fetched from adventofcode.com if omitted")]
[positional-arguments]
readme-day day="" title="" year=default_year:
    #!/usr/bin/env bash
    set -euo pipefail

    year='{{year}}'

    marker="<!-- aoc:$year:insert-before -->"
    if ! grep -qF -- "$marker" README.md; then
        echo "README.md has no $marker line for the $year table" >&2
        exit 1
    fi

    dir=src/y$year
    day=${1:-}
    day=${day#day}
    if [[ -z $day ]]; then
        for ((day = 25; day > 0; day--)); do
            printf -v padded '%02d' "$day"
            [[ -f $dir/day$padded.rs ]] && break
        done
        if (( day == 0 )); then
            echo "No day sources in $dir; run just add-day first" >&2
            exit 1
        fi
    fi
    day=$((10#$day))
    printf -v module 'day%02d' "$day"
    if [[ ! -f $dir/$module.rs ]]; then
        echo "Expected $dir/$module.rs; run just add-day $day first" >&2
        exit 1
    fi

    url="https://adventofcode.com/$year/day/$day"
    if grep -qF -- "]($url)" README.md; then
        echo "README.md already has a row for $year day $day" >&2
        exit 1
    fi

    title=${2:-}
    if [[ -z $title ]]; then
        unlock=$(perl -MTime::Local -e 'print timegm(0, 0, 5, $ARGV[1], 11, $ARGV[0])' "$year" "$day")
        if (( $(date +%s) < unlock )); then
            echo "$year day $day has not unlocked yet; pass its title or wait until $(date -r "$unlock" '+%Y-%m-%d %H:%M %Z')" >&2
            exit 1
        fi
        # Identify the request in the same product (contact) format as aoc-harness's downloads.
        curl_version=$(curl --version | awk 'NR == 1 { print $2 }')
        user_agent="advent-of-code-justfile (https://github.com/pedantic79/advent-of-code) curl/$curl_version"
        title=$(curl -fsSL -A "$user_agent" "$url" | perl -ne '
            next unless m{<h2>--- Day \d+: (.*?) ---</h2>};
            $_ = $1;
            s/&quot;/"/g; s/&#39;|&apos;/\x27/g; s/&lt;/</g; s/&gt;/>/g; s/&amp;/&/g;
            print;
            exit;
        ')
        if [[ -z $title ]]; then
            echo "Could not read the title from $url; pass it as the second argument" >&2
            exit 1
        fi
    fi

    # Keep the table sorted: insert before the first later day, or before the marker.
    row="| $day | [$title]($url) | [$module.rs]($dir/$module.rs) |"
    ROW=$row MARKER=$marker DAY=$day YEAR=$year awk '
        $0 == "<summary><strong>" ENVIRON["YEAR"] "</strong></summary>" { in_year = 1 }
        in_year && !done && ($0 == ENVIRON["MARKER"] || (match($0, /^\| [0-9]+ \|/) && substr($0, 3, RLENGTH - 4) + 0 > ENVIRON["DAY"] + 0)) {
            print ENVIRON["ROW"]
            done = 1
        }
        { print }
    ' README.md > README.md.tmp
    mv README.md.tmp README.md
    echo "Added $year day $day ($title) to README.md"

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
[group("-y/--year YYYY picks the year")]
[arg("year", long="year", short="y", pattern="[0-9]{4}", help="Event year")]
[arg("day", pattern="(day)?(0?[1-9]|1[0-9]|2[0-5])", help="Day from 1 to 25, as 8, 08, day8, or day08")]
[arg("part", pattern="1|2", help="Puzzle part")]
samply day part year=default_year:
    cargo aoc-harness profile --year {{year}} --day {{trim_start_match(day, "day")}} --part {{part}} --family solver --profiler samply

# Profile a day's solver for one part with Linux perf.
[group("-y/--year YYYY picks the year")]
[arg("year", long="year", short="y", pattern="[0-9]{4}", help="Event year")]
[arg("day", pattern="(day)?(0?[1-9]|1[0-9]|2[0-5])", help="Day from 1 to 25, as 8, 08, day8, or day08")]
[arg("part", pattern="1|2", help="Puzzle part")]
perf day part year=default_year:
    cargo aoc-harness profile --year {{year}} --day {{trim_start_match(day, "day")}} --part {{part}} --family solver --profiler perf

# Run a year's library tests, including regressions; a day number selects that day.
[group("-y/--year YYYY picks the year")]
[arg("year", long="year", short="y", pattern="[0-9]{4}", help="Event year")]
[arg("day", pattern="((day)?(0?[1-9]|1[0-9]|2[0-5]))?", help="Day from 1 to 25, as 8, 08, day8, or day08")]
[positional-arguments]
test day="" year=default_year:
    #!/usr/bin/env bash
    set -euo pipefail

    year='{{year}}'
    filter="y$year::"
    day=${1:-}
    day=${day#day}
    if [[ -n $day ]]; then
        printf -v filter 'y%s::day%02d::' "$year" "$((10#$day))"
    fi

    exec cargo test --lib --all-features -- "$filter"

# Run only the regression tests, which check answers on the real inputs; a day number selects that day.
[group("-y/--year YYYY picks the year")]
[arg("year", long="year", short="y", pattern="[0-9]{4}|all", help="Event year, or all")]
[arg("day", pattern="((day)?(0?[1-9]|1[0-9]|2[0-5]))?", help="Day from 1 to 25, as 8, 08, day8, or day08")]
[positional-arguments]
regression day="" year=default_year:
    #!/usr/bin/env bash
    set -euo pipefail

    year='{{year}}'
    year_pattern=$year
    if [[ $year == all ]]; then
        year_pattern='[0-9]{4}'
    fi

    day_pattern='[0-9]{2}'
    day=${1:-}
    day=${day#day}
    if [[ -n $day ]]; then
        printf -v day_pattern '%02d' "$((10#$day))"
    fi

    # libtest filters only match any one substring, so list the tests and pick the regressions by name.
    tests=()
    while IFS= read -r name; do
        tests+=("$name")
    done < <(cargo test --lib --all-features -- --list \
        | sed -nE "s/^(y${year_pattern}::day${day_pattern}::tests::regression::[^:]+): test$/\1/p")

    if (( ${#tests[@]} == 0 )); then
        echo "No regression tests match year '$year'${day:+ day $day}" >&2
        exit 1
    fi

    exec cargo test --lib --all-features -- --exact "${tests[@]}"

# Rerun matching library tests when files change; a day number selects that day of the year.
[group("-y/--year YYYY picks the year")]
[arg("year", long="year", short="y", pattern="[0-9]{4}", help="Event year")]
[arg("filter", help="Test-name filter, or a day from 1 to 25 as 8, 08, day8, or day08")]
[positional-arguments]
watch-test filter year=default_year:
    #!/usr/bin/env bash
    set -euo pipefail

    export AOC_TEST_FILTER="$1"
    if [[ $1 =~ ^(day)?(0?[1-9]|1[0-9]|2[0-5])$ ]]; then
        printf -v AOC_TEST_FILTER 'y%s::day%02d::' '{{year}}' "$((10#${BASH_REMATCH[2]}))"
    fi

    exec cargo watch -x 'test --lib --all-features -- --no-capture --test-threads=1 "$AOC_TEST_FILTER"'

# Wait for a day's puzzle to unlock, download its input, and add its README row.
[group("-y/--year YYYY picks the year")]
[arg("year", long="year", short="y", pattern="[0-9]{4}", help="Event year")]
[arg("day", pattern="(day)?(0?[1-9]|1[0-9]|2[0-5])", help="Day from 1 to 25, as 8, 08, day8, or day08")]
[positional-arguments]
wait-get-input day year=default_year:
    #!/usr/bin/env bash
    set -euo pipefail

    year='{{year}}'
    day=$1
    day=$((10#${day#day}))

    # Puzzles unlock at midnight EST (05:00 UTC); wait a few seconds past it.
    unlock=$(perl -MTime::Local -e 'print timegm(0, 0, 5, $ARGV[1], 11, $ARGV[0])' "$year" "$day")
    if (( $(date +%s) < unlock + 4 )); then
        echo "Waiting until $(date -r "$((unlock + 4))" '+%Y-%m-%d %H:%M:%S %Z') for $year day $day"
        printf -v until '%s-12-%02d 00:00:04 -05:00' "$year" "$day"
        caffeinate -disu sleep-progress -p -u "$until"
    fi

    cargo aoc-harness input --year "$year" --day "$day"
    (cd input && git checkout main)

    if grep -qF -- "](https://adventofcode.com/$year/day/$day)" README.md; then
        exit 0
    fi
    if ! '{{just_executable()}}' --justfile '{{justfile()}}' readme-day "$day" --year "$year"; then
        echo "Run just readme-day $day [title] to add its README row" >&2
    fi
