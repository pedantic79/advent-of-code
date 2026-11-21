use aoc_harness::aoc_lib;

pub mod common;

pub mod y2019;
pub mod y2020;
pub mod y2021;
pub mod y2022;
pub mod y2023;
pub mod y2024;
pub mod y2025;
pub mod y2026;

aoc_lib! {
    years = {
        2019 => y2019,
        2020 => y2020,
        2021 => y2021,
        2022 => y2022,
        2023 => y2023,
        2024 => y2024,
        2025 => y2025,
        2026 => y2026,
    },
    default_year = 2026,
}
