//! Phase 17: units (działy) of an imported rozkład. the pilot teacher's rozkład has no działy - the topics
//! run in blocks that end with a test ("Zaliczenie"), sometimes followed by "Omówienie
//! zaliczenia". Each block becomes a unit titled by its first ordinary topic, with the test as its
//! milestone. Ranges (seq, periods) are filled in by `generation::assign_ranges`.

use crate::generation::{Milestone, Unit};
use crate::rozklad_import::ImportedTopic;

/// Units for the imported topics (blocks closed by a test; the review of a test stays with it).
pub fn units(topics: &[ImportedTopic]) -> Vec<Unit> {
    let mut blocks: Vec<Vec<&ImportedTopic>> = vec![Vec::new()];
    for t in topics {
        // A block is closed once it holds its test; only the test's review may still join it.
        let closed = blocks
            .last()
            .is_some_and(|b| b.iter().any(|l| l.checkpoint == Some("test")));
        if closed && t.checkpoint != Some("review_test") {
            blocks.push(Vec::new());
        }
        if let Some(b) = blocks.last_mut() {
            b.push(t);
        }
    }
    blocks.retain(|b| !b.is_empty());
    let mut seq = 1;
    blocks
        .iter()
        .enumerate()
        .map(|(i, b)| {
            let title = b
                .iter()
                .find(|t| t.checkpoint.is_none())
                .or(b.first())
                .map(|t| t.topic.clone())
                .unwrap_or_default();
            let milestone = b
                .iter()
                .find(|t| t.checkpoint == Some("test"))
                .map(|t| Milestone {
                    kind: "test".into(),
                    title: t.topic.clone(),
                });
            // Phase 22 (C3): a topic of N hours is N lessons.
            let n: u32 = b.iter().map(|t| t.hours.max(1)).sum();
            let u = Unit {
                index: i as u32 + 1,
                title,
                lessons: n,
                goals: vec![],
                milestone,
                from_seq: seq,
                to_seq: seq + n - 1,
                from_period: 1,
                to_period: 1,
            };
            seq += n;
            u
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::units;
    use crate::rozklad_import::parse;

    #[test]
    fn test_blocks_end_with_the_test_and_keep_its_review() {
        let text = "1. Czym są dane?\n2. Dane pierwotne\n3. Zaliczenie\n4. Omówienie zaliczenia\n5. Badania radia\n6. Sprawdzian\n7. Podsumowanie całorocznej pracy\n";
        let u = units(&parse(text).topics);
        assert_eq!(u.len(), 3);
        assert_eq!(
            (u[0].title.as_str(), u[0].lessons, u[0].to_seq),
            ("Czym są dane?", 4, 4)
        );
        assert_eq!(
            u[0].milestone.as_ref().map(|m| m.title.as_str()),
            Some("Zaliczenie")
        );
        assert_eq!((u[1].from_seq, u[1].to_seq), (5, 6));
        assert_eq!(
            (u[2].title.as_str(), u[2].milestone.is_none()),
            ("Podsumowanie całorocznej pracy", true)
        );
    }

    #[test]
    fn test_pilot_rozklad_gives_ten_units() {
        let r = parse(include_str!("../../../../data/import-fixtures/zkr-ocr.txt"));
        let u = units(&r.topics);
        assert_eq!(u.len(), 10);
        assert_eq!(u.iter().map(|x| x.lessons).sum::<u32>(), 90);
        assert_eq!(u[6].to_seq, 67, "Omówienie zaliczenia stays with its block");
        let browser = parse(include_str!(
            "../../../../data/import-fixtures/zkr-ocr-browser.txt"
        ));
        assert_eq!(
            units(&browser.topics).len(),
            10,
            "browser OCR of the same scan"
        );
    }
}
