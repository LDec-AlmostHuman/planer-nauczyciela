//! Parts of a unit (2026-11-10): balanced parts of at most `PART_MAX` lessons and what each
//! request asks for (the whole unit, or one part with the lessons already written).

use domain::generation::Unit;

/// Most lessons asked for in one request.
pub const PART_MAX: u32 = 6;

/// One part of a unit: lessons `first..first+count-1` (1-based within the unit).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Part {
    /// First lesson of the part within the unit.
    pub first: u32,
    /// Lessons in the part.
    pub count: u32,
    /// Topics of the unit's lessons already written (continuity, no repeats).
    pub earlier: Vec<String>,
}

/// Balanced parts of at most `max` lessons: 13 -> 5, 4, 4.
pub fn parts(n: u32, max: u32) -> Vec<(u32, u32)> {
    let k = n.div_ceil(max.max(1)).max(1);
    let (base, extra) = (n / k, n % k);
    let mut first = 1;
    (0..k)
        .map(|i| {
            let count = base + u32::from(i < extra);
            let p = (first, count);
            first += count;
            p
        })
        .filter(|p| p.1 > 0)
        .collect()
}

/// What the request asks for: the whole unit, or one part of it.
pub fn task_line(unit: &Unit, part: &Part) -> String {
    if part.first == 1 && part.count >= unit.lessons {
        return format!(
            "Rozpisz dział {} \"{}\" na dokładnie {} lekcji po 45 minut (lekcje nr {}-{} w roku).",
            unit.index, unit.title, unit.lessons, unit.from_seq, unit.to_seq
        );
    }
    let last = part.first + part.count - 1;
    let mut s = format!(
        "Dział {} \"{}\" ma {} lekcji (nr {}-{} w roku). Rozpisz teraz tylko lekcje {}-{} tego działu: \
dokładnie {} lekcji po 45 minut (lekcje nr {}-{} w roku).",
        unit.index,
        unit.title,
        unit.lessons,
        unit.from_seq,
        unit.to_seq,
        part.first,
        last,
        part.count,
        unit.from_seq + part.first - 1,
        unit.from_seq + last - 1
    );
    if !part.earlier.is_empty() {
        s.push_str(&format!(
            "\nLekcje 1-{} tego działu są już rozpisane (nie powtarzaj ich): {}.",
            part.first - 1,
            part.earlier.join("; ")
        ));
    }
    s
}

/// True when the part ends the unit (its milestone belongs there).
pub fn ends_unit(unit: &Unit, part: &Part) -> bool {
    part.first + part.count > unit.lessons
}
