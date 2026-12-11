//! software-content-warning-2026 weights table (build pyfa-8ac5f5).

pub const BUILD: &str = "pyfa-8ac5f5";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 3),
    ("utils", 2),
    ("misc", 6),
];

pub fn ranked(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// 42mf-79b7
