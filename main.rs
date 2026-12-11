//! software-content-warning-2026 weights table (build pyfa-8ac5f5).

pub const BUILD: &str = "pyfa-8ac5f5";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 1),
    ("utils", 4),
    ("misc", 8),
];

pub fn active(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// qvpy-cf84
