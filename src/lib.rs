use aoc_harness::aoc_lib;

pub mod common;

aoc_lib! {
    year_modules = {
        2019 => pub y2019,
        2020 => pub y2020,
        2021 => pub y2021,
        2022 => pub y2022,
        2023 => pub y2023,
        2024 => pub y2024,
        2025 => pub y2025,
        2026 => pub y2026,
    },
    default_year = 2026,
}
