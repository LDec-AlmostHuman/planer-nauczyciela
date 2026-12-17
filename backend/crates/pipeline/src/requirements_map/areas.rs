//! Phase 25 step 10 (2026-12-12): a long list is asked area by area before requirement by
//! requirement. Rehearsal on Bielik 11B with the kit's settings (llama.cpp b12124, 8 threads,
//! one slot, on the MS-R1's CPU): the judge takes about 5.4 s a question. Polski LO's 110
//! requirements cost 9.5 min per unit - its "częściowo" answers fell in 8 of its 9 headings, so
//! asking a heading first would prune nothing there, and polski stays below `AREA_FIRST`.
//! Edukacja wczesnoszkolna's whole text has 363 requirements in 12 areas - polonistyczna,
//! matematyczna, … język obcy, mniejszości, kaszubski, etyka - about 33 min per unit, most of
//! it about areas a unit does not touch (a class teacher's unit on autumn in the park and the
//! kashubian language). One question per area, with its parts' titles; "nie" leaves its
//! requirements out unasked ("nie" for each), any other answer asks them one by one as before.
//!
//! The same rehearsal, areas first (2026-12-12 03:00): 79 questions fewer, 61 -> 47 min for the
//! unit - and two flaws the flat judge had as well. The area "język mniejszości" was "słabo"
//! for a Polish unit and so still asked; and its "rozpoznaje i nazywa litery alfabetu," is word
//! for word 2.3.a (język obcy) and 3.3.a (mniejszości) - asked by its text alone, the judge said
//! "tak", and the letter lesson got 3.3.a. So the areas take the requirements' own rule
//! (`judge::shortlist`: "tak" and "częściowo", else "słabo"), each requirement's question names
//! its area, and the lesson step's list is grouped under the areas' titles.

use domain::generation::ClassContext;
use domain::plan::official::EXTENDED_PREFIX;

/// A list longer than this is asked area by area first: three times PGF.08's 46, above polski's
/// 110 (the module note).
pub const AREA_FIRST: usize = 150;
/// Parts named in an area's question.
const PARTS: usize = 10;

/// An area of the class's list: a top-level heading with requirements under it.
#[derive(Debug, Clone, PartialEq)]
pub struct Area {
    /// The heading's title.
    pub title: String,
    /// Its subsections' titles (up to `PARTS`), to say what the area holds.
    pub parts: Vec<String>,
    /// Indices of its requirements in the class's list.
    pub members: Vec<usize>,
}

/// The top-level heading code of a requirement code ("1.2.a" -> "1", "ZR I.1.3" -> "I").
fn top(code: &str) -> &str {
    let body = code.strip_prefix(EXTENDED_PREFIX).unwrap_or(code);
    body.split('.').next().unwrap_or(body)
}

/// The areas to ask first: none for a list up to `AREA_FIRST`, without headings, or with fewer
/// than two areas. A requirement with no top-level heading belongs to no area and is always
/// asked.
pub fn areas(c: &ClassContext) -> Vec<Area> {
    if c.podstawa.len() <= AREA_FIRST {
        return Vec::new();
    }
    let mut out: Vec<(&str, Area)> = Vec::new();
    for (i, r) in c.podstawa.iter().enumerate() {
        let key = top(&r.code);
        let Some(head) = c.podstawa_sections.iter().find(|s| s.code == key) else {
            continue;
        };
        match out.iter_mut().find(|(k, _)| *k == key) {
            Some((_, a)) => a.members.push(i),
            None => {
                let below = format!("{key}.");
                let parts = c
                    .podstawa_sections
                    .iter()
                    .filter(|s| {
                        s.code
                            .strip_prefix(&below)
                            .is_some_and(|rest| !rest.contains('.'))
                    })
                    .map(|s| s.title.trim_end_matches(':').trim().to_string())
                    .filter(|t| !t.is_empty())
                    .take(PARTS)
                    .collect();
                out.push((
                    key,
                    Area {
                        title: head.title.clone(),
                        parts,
                        members: vec![i],
                    },
                ));
            }
        }
    }
    if out.len() < 2 {
        return Vec::new();
    }
    out.into_iter().map(|(_, a)| a).collect()
}

/// The area of each requirement of the class's list (index into `areas`), if any.
pub fn area_of(areas: &[Area], total: usize) -> Vec<Option<usize>> {
    let mut of = vec![None; total];
    for (k, a) in areas.iter().enumerate() {
        for m in &a.members {
            of[*m] = Some(k);
        }
    }
    of
}

/// Which requirements go unasked: those of an area not in `kept` (indices into `areas`).
pub fn skipped(areas: &[Area], kept: &[usize], total: usize) -> Vec<bool> {
    area_of(areas, total)
        .into_iter()
        .map(|a| a.is_some_and(|k| !kept.contains(&k)))
        .collect()
}

/// The lesson step's list: one "- text" line per choice; with areas, grouped under their titles
/// in the list's order, choices without an area last.
pub fn block(areas: &[Area], keep: &[usize], texts: &[String]) -> String {
    let line = |t: &String| format!("- {t}");
    if areas.is_empty() {
        return texts.iter().map(line).collect::<Vec<_>>().join("\n");
    }
    let mut out = Vec::new();
    for a in areas {
        let mine: Vec<String> = keep
            .iter()
            .zip(texts)
            .filter(|(i, _)| a.members.contains(i))
            .map(|(_, t)| line(t))
            .collect();
        if !mine.is_empty() {
            out.push(format!("{}:", a.title));
            out.extend(mine);
        }
    }
    out.extend(
        keep.iter()
            .zip(texts)
            .filter(|(i, _)| !areas.iter().any(|a| a.members.contains(i)))
            .map(|(_, t)| line(t)),
    );
    out.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use domain::plan::curriculum::{OfficialRequirement, Section};

    fn ctx(codes: &[&str], sections: &[(&str, &str)]) -> ClassContext {
        let mut c = crate::outline::tests::ctx(12);
        c.podstawa = codes
            .iter()
            .map(|k| OfficialRequirement {
                code: k.to_string(),
                text: format!("tekst {k}"),
                optional: None,
            })
            .collect();
        c.podstawa_sections = sections
            .iter()
            .map(|(k, t)| Section {
                code: k.to_string(),
                title: t.to_string(),
            })
            .collect();
        c
    }

    #[test]
    fn test_a_long_list_is_grouped_by_its_top_headings() {
        let mut codes: Vec<String> = (1..=100).map(|i| format!("1.1.{i}")).collect();
        codes.extend((1..=60).map(|i| format!("5.2.{i}")));
        codes.push("X.1".into());
        let refs: Vec<&str> = codes.iter().map(String::as_str).collect();
        let c = ctx(
            &refs,
            &[
                ("1", "Edukacja językowa – polonistyczna"),
                ("1.1", "komunikacja – uczeń:"),
                ("1.2", "czytanie"),
                ("5", "Edukacja matematyczna"),
                ("5.2", "liczby"),
            ],
        );
        let a = areas(&c);
        assert_eq!(a.len(), 2);
        assert_eq!(a[0].title, "Edukacja językowa – polonistyczna");
        assert_eq!(a[0].parts, ["komunikacja – uczeń", "czytanie"]);
        assert_eq!((a[0].members.len(), a[1].members.len()), (100, 60));
        assert_eq!(a[1].members[0], 100);
        // X.1 has no top heading: no area, always asked.
        assert!(a.iter().all(|x| !x.members.contains(&160)));
        let skip = skipped(&a, &[0], 161);
        assert_eq!(skip.iter().filter(|s| **s).count(), 60);
        assert!(!skip[0] && skip[100] && !skip[160]);
        assert_eq!(area_of(&a, 161)[100], Some(1));
        // The lesson step's list: grouped, the requirement without an area last.
        let texts = ["a", "b", "x"].map(String::from);
        assert_eq!(
            block(&a, &[0, 100, 160], &texts),
            "Edukacja językowa – polonistyczna:\n- a\nEdukacja matematyczna:\n- b\n- x"
        );
        assert_eq!(block(&[], &[0, 160], &texts[..2]), "- a\n- b");
    }

    #[test]
    fn test_a_short_list_or_one_area_asks_no_area() {
        let codes: Vec<String> = (1..=110).map(|i| format!("I.1.{i}")).collect();
        let refs: Vec<&str> = codes.iter().map(String::as_str).collect();
        assert!(areas(&ctx(&refs, &[("I", "Kształcenie literackie")])).is_empty());
        let codes: Vec<String> = (1..=200).map(|i| format!("ZR I.1.{i}")).collect();
        let refs: Vec<&str> = codes.iter().map(String::as_str).collect();
        assert!(
            areas(&ctx(&refs, &[("I", "Kształcenie literackie")])).is_empty(),
            "one area"
        );
        assert!(areas(&ctx(&refs, &[])).is_empty(), "no headings");
        assert_eq!(top("ZR I.1.3"), "I");
        assert_eq!(top("D.1"), "D");
    }
}
