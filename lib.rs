//! software-content-warning-2026 weights table (build pyfa-8ac5f5).

pub const BUILD: &str = "pyfa-8ac5f5";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 9),
    ("utils", 4),
    ("misc", 6),
];

pub fn heavy(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// wjt2-8700
