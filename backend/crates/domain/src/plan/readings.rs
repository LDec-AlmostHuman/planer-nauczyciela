//! A podstawa's reading lists (Phase 25 B3, 2026-12-12, the user: "Yes, for the assistant") -
//! polski's "Lektura obowiązkowa" and "Przykładowe lektury uzupełniające", kaszubski's "Lista
//! lektur", łacina's "Kanon tekstów", etyka's and filozofia's - word for word, read from the
//! official text by `materials/build/podstawa_lektury.py`. The year plan and the studio suggest
//! texts from them; a lesson keeps one in its `reading`, and the obligatory ones are marked.

use serde::{Deserialize, Serialize};

/// A group of a reading list: the items under one heading of the act.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReadingGroup {
    /// Code, "L1"; "ZR L1" for the zakres rozszerzony (polski's right-hand column, łacina's
    /// kanon), as its requirements - a class in zakres podstawowy does not see it.
    pub code: String,
    /// The list's heading, "Lektura obowiązkowa"; none for a paragraph standing alone ("Lektura
    /// uzupełniająca do wyboru przez nauczyciela lub zaproponowana przez uczniów.").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub list: Option<String>,
    /// The group's own heading under the list's, "1. Utwory literackie poznawane w całości".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The act makes the list obligatory ("Lektura obowiązkowa"); not where it gives examples or
    /// recommendations ("Przykładowe …", "zalecanych", "polecanych").
    #[serde(default)]
    pub obligatory: bool,
    /// The act's words under the heading that are no item ("W każdej klasie obowiązkowo jest
    /// poznawana co najmniej jedna pozycja książkowa …").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// Items, in the act's numbering.
    #[serde(default)]
    pub items: Vec<ReadingItem>,
}

/// One item of a reading list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReadingItem {
    /// Code, "L1.5" ("ZR L1.3").
    pub code: String,
    /// Text as the act prints it, "Adam Mickiewicz, Dziady cz. III;".
    pub text: String,
    /// The catalogue reading it is (`catalog::readings`, the readings with drawn covers): a
    /// lesson keeps that code, so it keeps its cover.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub catalog: Option<String>,
}

impl ReadingGroup {
    /// The zakres rozszerzony's group.
    pub fn extended(&self) -> bool {
        self.code.starts_with(super::official::EXTENDED_PREFIX)
    }

    /// Its headings as one line: "Lektura obowiązkowa - 1. Utwory literackie poznawane w
    /// całości"; empty for a paragraph standing alone.
    pub fn heading(&self) -> String {
        [self.list.as_deref(), self.title.as_deref()]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(" - ")
    }
}

impl ReadingItem {
    /// The code a lesson keeps for it: its catalogue reading's, else its own.
    pub fn lesson_code(&self) -> &str {
        self.catalog.as_deref().unwrap_or(&self.code)
    }
}

/// The class's part of the lists, as its part of the requirements
/// (`official::for_class`): the zakres rozszerzony's groups only for an extended class; with a
/// zakres rozszerzony standing alone, only those for it.
pub fn for_class(groups: &[ReadingGroup], extended: bool, standalone: bool) -> Vec<ReadingGroup> {
    groups
        .iter()
        .filter(|g| {
            if extended {
                g.extended() || !standalone
            } else {
                !g.extended()
            }
        })
        .cloned()
        .collect()
}

/// The item a lesson's reading code names - its own code, or the catalogue reading it is - with
/// its group.
pub fn find<'a>(
    groups: &'a [ReadingGroup],
    code: &str,
) -> Option<(&'a ReadingGroup, &'a ReadingItem)> {
    groups.iter().find_map(|g| {
        g.items
            .iter()
            .find(|i| i.code == code || i.catalog.as_deref() == Some(code))
            .map(|i| (g, i))
    })
}

/// What a file's lists must keep (the import refuses the file otherwise): codes once each, an
/// item's code under its group's ("L1" -> "L1.n"), no empty text, a group with items or a note.
pub fn check(groups: &[ReadingGroup]) -> Result<(), String> {
    let mut seen = std::collections::HashSet::new();
    for g in groups {
        if !seen.insert(g.code.as_str()) {
            return Err(format!("reading group {} twice", g.code));
        }
        let own = g.code.trim_start_matches(super::official::EXTENDED_PREFIX);
        if !own.starts_with('L') || own[1..].parse::<u32>().is_err() {
            return Err(format!("reading group code {}", g.code));
        }
        if g.items.is_empty() && g.note.as_deref().is_none_or(|n| n.trim().is_empty()) {
            return Err(format!(
                "reading group {} has neither items nor a note",
                g.code
            ));
        }
        for i in &g.items {
            let under = i
                .code
                .strip_prefix(&g.code)
                .and_then(|n| n.strip_prefix('.'));
            if under.is_none_or(|n| n.parse::<u32>().is_err()) {
                return Err(format!("reading item {} not under {}", i.code, g.code));
            }
            if !seen.insert(i.code.as_str()) {
                return Err(format!("reading item {} twice", i.code));
            }
            if i.text.trim().is_empty() {
                return Err(format!("reading item {} without text", i.code));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn group(code: &str, obligatory: bool, items: &[(&str, &str, Option<&str>)]) -> ReadingGroup {
        ReadingGroup {
            code: code.into(),
            list: Some("Lektura obowiązkowa".into()),
            title: Some("1. Utwory literackie poznawane w całości".into()),
            obligatory,
            note: None,
            items: items
                .iter()
                .map(|(c, t, k)| ReadingItem {
                    code: (*c).into(),
                    text: (*t).into(),
                    catalog: k.map(Into::into),
                })
                .collect(),
        }
    }

    #[test]
    fn test_a_class_sees_its_zakres_and_a_lesson_finds_its_item_by_either_code() {
        let all = vec![
            group(
                "L1",
                true,
                &[(
                    "L1.5",
                    "Adam Mickiewicz, Dziady cz. III;",
                    Some("dziady_iii"),
                )],
            ),
            group(
                "ZR L1",
                true,
                &[("ZR L1.3", "Juliusz Słowacki, Kordian;", Some("kordian"))],
            ),
        ];
        assert_eq!(for_class(&all, false, false).len(), 1);
        assert_eq!(for_class(&all, true, false).len(), 2);
        let alone = for_class(&all, true, true);
        assert_eq!(alone.len(), 1);
        assert!(alone[0].extended());
        assert_eq!(
            find(&all, "dziady_iii").map(|(_, i)| i.code.as_str()),
            Some("L1.5")
        );
        assert_eq!(
            find(&all, "ZR L1.3").map(|(g, _)| g.code.as_str()),
            Some("ZR L1")
        );
        assert!(find(&all, "lalka").is_none());
        assert_eq!(all[0].items[0].lesson_code(), "dziady_iii");
        assert_eq!(
            all[0].heading(),
            "Lektura obowiązkowa - 1. Utwory literackie poznawane w całości"
        );
    }

    #[test]
    fn test_the_import_refuses_lists_it_could_not_link_to() {
        let ok = vec![group("L1", true, &[("L1.1", "Sofokles, Antygona;", None)])];
        assert!(check(&ok).is_ok());
        let twice = vec![ok[0].clone(), ok[0].clone()];
        assert!(check(&twice).is_err());
        let astray = vec![group("L1", true, &[("L2.1", "Sofokles, Antygona;", None)])];
        assert!(check(&astray).is_err());
        let empty = vec![group("L2", false, &[])];
        assert!(check(&empty).is_err());
        let mut noted = empty.clone();
        noted[0].note = Some("Lektura uzupełniająca do wyboru przez nauczyciela.".into());
        assert!(check(&noted).is_ok());
    }
}
