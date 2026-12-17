//! Podstawa programowa documents (versioned reference data) and the diff between two versions,
//! used to tell teachers what changed and which lessons it affects.

use serde::{Deserialize, Serialize};

/// One official requirement.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OfficialRequirement {
    /// Code, e.g. "I.1.2".
    pub code: String,
    /// Text.
    pub text: String,
    /// The act's word when it leaves the requirement to the teacher (Phase 25 B2, 2026-12-12):
    /// "fakultatywne" or "do wyboru"; none for a requirement every class covers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub optional: Option<String>,
}

/// The act's words for an optional requirement (`OfficialRequirement::optional`).
pub const OPTIONAL_WORDS: [&str; 2] = ["fakultatywne", "do wyboru"];

/// An official heading of the document (Phase 25, 2026-12-11): "I" "Kształcenie literackie i
/// kulturowe", "I.1" "Czytanie utworów literackich". A long list is narrowed in a local model's
/// prompt to these headings and the requirements nearest the task (`pipeline::prompts_podstawa`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Section {
    /// Code, e.g. "I.1".
    pub code: String,
    /// Title as the document prints it.
    pub title: String,
}

/// Import file of `portalctl import-podstawa` (converted from the official document).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CurriculumFile {
    /// Subject code.
    pub subject: String,
    /// School type code.
    pub school_type: String,
    /// Further school types with the same text (Phase 25: one annex serves liceum, liceum dla
    /// dorosłych and technikum); the file is imported once per type.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub also_school_types: Vec<String>,
    /// Version label, e.g. "2024-09".
    pub version: String,
    /// Title of the legal act.
    pub title: String,
    /// Where the official text is published.
    pub source_url: String,
    /// Publication date.
    pub published: chrono::NaiveDate,
    /// Official headings (Phase 25); none in a document converted before them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sections: Vec<Section>,
    /// The zakres rozszerzony is a list of its own that restates the basic one (Phase 25:
    /// biologia, chemia, fizyka), so an extended class follows it alone; otherwise it adds to the
    /// basic list ("spełnia wymagania określone dla zakresu podstawowego, a ponadto").
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub extended_standalone: bool,
    /// Codes whose text a later reading of the same official text corrected in words, not only
    /// in typesetting (Phase 25 stage 4c, 2026-12-11: chemia SP 3.4's nuclide symbol, an image
    /// the first reading had missed). Named in the file, so the import sets them in place - the
    /// act did not change, so no class is told it did - and any other change of words under a
    /// loaded version is still refused.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub corrected: Vec<String>,
    /// Requirements.
    pub requirements: Vec<OfficialRequirement>,
    /// The reading lists (Phase 25 B3, 2026-12-12), word for word; none for a subject without.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub readings: Vec<super::readings::ReadingGroup>,
}

impl CurriculumFile {
    /// Every school type the file is for, the main one first.
    pub fn school_types(&self) -> Vec<&str> {
        let mut all = vec![self.school_type.as_str()];
        for t in &self.also_school_types {
            if !all.contains(&t.as_str()) {
                all.push(t);
            }
        }
        all
    }

    /// The same document for one of its school types.
    pub fn for_school_type(&self, school_type: &str) -> CurriculumFile {
        CurriculumFile {
            school_type: school_type.to_string(),
            also_school_types: Vec::new(),
            ..self.clone()
        }
    }
}

/// An invented demo version (Phase 10 showcase): its title says "wersja demonstracyjna". Such a
/// version never outranks an official text and never produces an update against one (Phase 25).
pub fn is_demo(title: &str) -> bool {
    title.to_lowercase().contains("demonstracyjn")
}

/// Changed requirement.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Changed {
    /// Code.
    pub code: String,
    /// Old text.
    pub old: String,
    /// New text.
    pub new: String,
}

/// Difference between two versions.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Diff {
    /// New codes.
    pub added: Vec<OfficialRequirement>,
    /// Codes no longer present.
    pub removed: Vec<OfficialRequirement>,
    /// Same code, different text.
    pub changed: Vec<Changed>,
}

impl Diff {
    /// Codes whose lessons need a look (changed or removed).
    pub fn touched(&self) -> Vec<&str> {
        self.changed
            .iter()
            .map(|c| c.code.as_str())
            .chain(self.removed.iter().map(|r| r.code.as_str()))
            .collect()
    }

    /// True when nothing changed.
    pub fn is_empty(&self) -> bool {
        self.added.is_empty() && self.removed.is_empty() && self.changed.is_empty()
    }
}

/// The same text, typeset differently (Phase 25, 2026-12-11): equal once superscripts and
/// subscripts are plain (NFKC: "CaCO₃" -> "CaCO3"), the "_"/"^" of a letter index ("K_a") is
/// gone and spaces are ignored. A loaded official text read better this way is corrected in
/// place; different words still need their own version label. Stage 3b (2026-12-11): and a
/// colon before a space - a list's lead-in keeps its printed colon before each item ("prezentuje
/// informacje: o właściwościach …").
pub fn same_reading(a: &str, b: &str) -> bool {
    use unicode_normalization::UnicodeNormalization;
    let fold = |s: &str| -> String {
        s.replace(": ", " ")
            .nfkc()
            .filter(|c| !c.is_whitespace() && *c != '_' && *c != '^')
            .collect()
    };
    fold(a) == fold(b)
}

/// Diff `old` -> `new` (whitespace differences are ignored).
pub fn diff(old: &[OfficialRequirement], new: &[OfficialRequirement]) -> Diff {
    let norm = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut d = Diff::default();
    for n in new {
        match old.iter().find(|o| o.code == n.code) {
            None => d.added.push(n.clone()),
            Some(o) if norm(&o.text) != norm(&n.text) => d.changed.push(Changed {
                code: n.code.clone(),
                old: o.text.clone(),
                new: n.text.clone(),
            }),
            Some(_) => {}
        }
    }
    d.removed = old
        .iter()
        .filter(|o| !new.iter().any(|n| n.code == o.code))
        .cloned()
        .collect();
    d
}
