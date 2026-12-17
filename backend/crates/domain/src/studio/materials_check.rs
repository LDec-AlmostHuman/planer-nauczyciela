//! Phase 21: limits of the new kinds' content, checked whenever it is generated or edited (the
//! shape alone is checked by serde). Kept small and plain: what a printed page or a spreadsheet
//! program can hold.

use super::materials_more::{ExitTicket, Spreadsheet, Test};

/// Most rows and columns of one sheet.
pub const SHEET_ROWS: usize = 200;
/// Most columns of one sheet (A-Z).
pub const SHEET_COLUMNS: usize = 26;

/// A test has groups with tasks and a scale from the highest grade down.
pub fn test(t: &Test) -> Result<(), String> {
    if t.variants.is_empty() || t.variants.iter().any(|v| v.questions.is_empty()) {
        return Err("test without tasks".into());
    }
    if t.scale.is_empty() || t.scale.iter().any(|s| s.from_percent > 100) {
        return Err("test scale".into());
    }
    if t.scale
        .windows(2)
        .any(|w| w[0].from_percent < w[1].from_percent)
    {
        return Err("test scale order".into());
    }
    Ok(())
}

/// An exit ticket has two to four prompts; its check question (Phase 22) names its answer.
pub fn exit_ticket(t: &ExitTicket) -> Result<(), String> {
    if !(2..=4).contains(&t.prompts.len()) || t.prompts.iter().any(|p| p.text.trim().is_empty()) {
        return Err("exit ticket prompts".into());
    }
    match &t.check {
        Some(q) => super::materials_pack::check_question(q),
        None => Ok(()),
    }
}

/// A spreadsheet has one to five sheets, each at most 200 rows of A-Z.
pub fn spreadsheet(s: &Spreadsheet) -> Result<(), String> {
    if !(1..=5).contains(&s.sheets.len()) {
        return Err("spreadsheet sheets".into());
    }
    for sh in &s.sheets {
        if sh.rows.is_empty() || sh.rows.len() > SHEET_ROWS {
            return Err("spreadsheet rows".into());
        }
        if sh.rows.iter().any(|r| r.len() > SHEET_COLUMNS) {
            return Err("spreadsheet columns".into());
        }
    }
    Ok(())
}
