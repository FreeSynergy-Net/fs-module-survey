//! Kit rows of the export (DS-8, G1), written down and PENDING: export is the host's `records.exchange` word plus the CSV
//! format package (its writer protects against spreadsheet formulas, for every module), not a command of this module.
//! Each row is `#[ignore]` with the reason; it turns into a real test when the survey sheet and the CSV format package exist.
//! Source of the rules: the old core's `tests/review.rs` and `tests/ai_apart.rs` (`csv_export_is_apart`).

const UNTIL: &str = "until the survey sheet + CSV format package (DS-8 G1)";

/// A cell whose text starts with `=`, `+`, `-`, `@`, a tab or a carriage return is written so a spreadsheet does not run it.
#[test]
#[ignore = "until the survey sheet + CSV format package (DS-8 G1)"]
fn a_formula_in_an_answer_is_not_run_by_the_spreadsheet() {
    unreachable!("{UNTIL}");
}

/// The exported rows of people and of AIs are two parts; no row of the people's part holds an AI answer.
#[test]
#[ignore = "until the survey sheet + CSV format package (DS-8 G1)"]
fn the_export_keeps_people_and_ais_apart() {
    unreachable!("{UNTIL}");
}

/// A lane below the smallest group exports nothing (the waiting rows stay in the box).
#[test]
#[ignore = "until the survey sheet + CSV format package (DS-8 G1)"]
fn a_lane_below_the_smallest_group_exports_nothing() {
    unreachable!("{UNTIL}");
}

/// An export holds no person, time or token of an anonymous survey.
#[test]
#[ignore = "until the survey sheet + CSV format package (DS-8 G1)"]
fn an_anonymous_export_names_nobody() {
    unreachable!("{UNTIL}");
}
