//! Demo only (Phase 10 showcase): an invented, clearly labelled "podstawa programowa" for język
//! polski in liceum in two versions. The demo class follows the first; the second version produces a
//! pending update notification with the affected lessons - so the whole flow can be shown. Real
//! schools load only official documents (`portalctl import-podstawa`).
//!
//! Phase 25 (2026-12-11, user: "Real text + labelled demo update"): the demo class follows the
//! official text (Dz.U. 2024 poz. 1019, `data/podstawa/polski-lo-technikum-2024.json`), which must
//! be loaded first. The invented newer version is derived from it - a few changed, added and
//! removed requirements named in the demo file - and still says it is a demo version, so the
//! update flow can be shown without a single invented line standing in for the official text.

use anyhow::{Context, Result, ensure};
use domain::plan::curriculum::{CurriculumFile, OfficialRequirement, Section, diff};
use domain::plan::readings::ReadingGroup;
use serde::Deserialize;
use sqlx::PgConnection;
use uuid::Uuid;

/// Podstawa part of the demo content file.
#[derive(Deserialize, Default)]
pub struct DemoPodstawa {
    #[serde(default)]
    podstawa: Option<Showcase>,
}

#[derive(Deserialize)]
struct Showcase {
    /// Official version the demo class follows.
    follows: String,
    /// The invented newer version, as changes to the official one.
    update: DemoUpdate,
}

#[derive(Deserialize)]
pub(crate) struct DemoUpdate {
    version: String,
    title: String,
    source_url: String,
    published: chrono::NaiveDate,
    #[serde(default)]
    changed: Vec<OfficialRequirement>,
    #[serde(default)]
    added: Vec<OfficialRequirement>,
    #[serde(default)]
    removed: Vec<String>,
}

impl DemoUpdate {
    /// The invented version: the official requirements with the demo's changes applied, under
    /// the official headings, with the official reading lists (Phase 25 B3).
    pub(crate) fn apply(
        &self,
        subject: &str,
        school_type: &str,
        official: &[OfficialRequirement],
        (sections, readings): (&[Section], &[ReadingGroup]),
    ) -> Result<CurriculumFile> {
        ensure!(
            self.title.to_lowercase().contains("demonstracyjn"),
            "demo podstawa must say it is a demo version"
        );
        let has = |code: &str| official.iter().any(|r| r.code == code);
        for code in self.changed.iter().map(|r| &r.code).chain(&self.removed) {
            ensure!(
                has(code),
                "demo update names {code}, not in the official text"
            );
        }
        for r in &self.added {
            ensure!(!has(&r.code), "demo update adds {}, already there", r.code);
        }
        let mut requirements: Vec<OfficialRequirement> = official
            .iter()
            .filter(|r| !self.removed.contains(&r.code))
            .map(|r| {
                self.changed
                    .iter()
                    .find(|c| c.code == r.code)
                    .unwrap_or(r)
                    .clone()
            })
            .collect();
        requirements.extend(self.added.iter().cloned());
        Ok(CurriculumFile {
            subject: subject.to_string(),
            school_type: school_type.to_string(),
            also_school_types: Vec::new(),
            version: self.version.clone(),
            title: self.title.clone(),
            source_url: self.source_url.clone(),
            published: self.published,
            sections: sections.to_vec(),
            // The demo update is derived from polski, whose zakres rozszerzony adds to the basic.
            extended_standalone: false,
            // An invented version of its own, never a corrected reading of a loaded one.
            corrected: Vec::new(),
            requirements,
            // The demo changes requirements only; its reading lists are the official ones.
            readings: readings.to_vec(),
        })
    }
}

/// Set the class's official version and notify the programme about the invented newer one.
pub async fn seed(
    tx: &mut PgConnection,
    school_id: Uuid,
    class: (Uuid, &str, &str),
    programme_id: Uuid,
    demo: &DemoPodstawa,
) -> Result<()> {
    let Some(p) = &demo.podstawa else {
        return Ok(());
    };
    let (class_id, subject, school_type) = class;
    let base = db::curriculum::by_version(tx, subject, school_type, &p.follows)
        .await?
        .with_context(|| {
            format!(
                "podstawa {subject} {school_type} {} is not loaded - run portalctl import-podstawa first",
                p.follows
            )
        })?;
    let official = db::curriculum::requirements(tx, base.id).await?;
    let newer = p.update.apply(
        subject,
        school_type,
        &official,
        (&base.sections, &base.readings),
    )?;
    let new_id = match db::curriculum::by_version(tx, subject, school_type, &newer.version).await? {
        // Phase 25: a demo version seeded before the headings (B3: the reading lists) gets them.
        Some(d) if d.sections != newer.sections || d.readings != newer.readings => {
            db::curriculum::set_sections(tx, d.id, &newer.sections, newer.extended_standalone)
                .await?;
            db::curriculum::set_readings(tx, d.id, &newer.readings).await?;
            d.id
        }
        Some(d) => d.id,
        None => db::curriculum::import(tx, &newer).await?,
    };
    db::curriculum::set_class_version(tx, class_id, &p.follows).await?;
    let d = diff(&official, &newer.requirements);
    let affected =
        api::podstawa::affected(&db::lessons::list(tx, programme_id).await?, &d.touched());
    db::curriculum_updates::add_update(
        tx,
        school_id,
        programme_id,
        new_id,
        &serde_json::to_value(&d)?,
        &serde_json::json!(affected),
    )
    .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn read(rel: &str) -> String {
        let path = format!("{}/../../../{rel}", env!("CARGO_MANIFEST_DIR"));
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
    }

    fn official() -> CurriculumFile {
        serde_json::from_str(&read("data/podstawa/polski-lo-technikum-2024.json"))
            .expect("official")
    }

    fn update(title: &str) -> DemoUpdate {
        DemoUpdate {
            version: "demo-x".into(),
            title: title.into(),
            source_url: String::new(),
            published: chrono::NaiveDate::from_ymd_opt(2026, 11, 30).unwrap(),
            changed: Vec::new(),
            added: Vec::new(),
            removed: Vec::new(),
        }
    }

    /// Phase 25: every requirement tag of demo class 4A - its lessons and its studio proposals -
    /// is an official code with the official text word for word, and the invented update changes
    /// exactly what the demo file names, touching lessons the showcase can point at.
    #[test]
    fn test_demo_tags_are_official_and_its_update_is_derived_from_the_official_text() {
        let official = official();
        let text = read("data/demo/polski-4a-liceum.json");
        let demo: Value = serde_json::from_str(&text).expect("demo file");
        let lessons = demo["lessons"].as_array().expect("lessons");
        let mut tags: Vec<&Value> = lessons
            .iter()
            .flat_map(|l| l["requirements"].as_array().expect("tags"))
            .collect();
        for d in demo["studio"].as_array().expect("studio") {
            tags.extend(
                d["proposal"]["requirements"]
                    .as_array()
                    .into_iter()
                    .flatten(),
            );
        }
        assert!(tags.len() > lessons.len(), "{}", tags.len());
        for t in &tags {
            let code = t["code"].as_str().expect("every demo tag has a code");
            let r = official.requirements.iter().find(|r| r.code == code);
            let r = r.unwrap_or_else(|| panic!("{code} is not in the official text"));
            assert_eq!(t["text"].as_str(), Some(r.text.as_str()), "{code}");
        }
        let showcase = serde_json::from_str::<DemoPodstawa>(&text)
            .expect("podstawa")
            .podstawa
            .expect("showcase");
        assert_eq!(showcase.follows, official.version);
        let newer = showcase
            .update
            .apply(
                "polski",
                "lo",
                &official.requirements,
                (&official.sections, &official.readings),
            )
            .expect("update");
        let d = diff(&official.requirements, &newer.requirements);
        assert_eq!((d.changed.len(), d.added.len(), d.removed.len()), (1, 1, 1));
        let touched = d.touched();
        let affected = lessons
            .iter()
            .filter(|l| {
                l["requirements"]
                    .as_array()
                    .expect("tags")
                    .iter()
                    .any(|r| touched.contains(&r["code"].as_str().unwrap_or_default()))
            })
            .count();
        assert!(affected >= 3, "{affected}");
    }

    /// A demo update says it is one, and changes or removes only codes the official text has.
    #[test]
    fn test_a_demo_update_is_labelled_and_names_real_codes() {
        let official = official().requirements;
        let unlabelled = update("Podstawa programowa 2027");
        assert!(
            unlabelled
                .apply("polski", "lo", &official, (&[], &[]))
                .is_err()
        );
        let mut unknown = update("WERSJA DEMONSTRACYJNA");
        unknown.removed = vec!["I.9.9".into()];
        assert!(
            unknown
                .apply("polski", "lo", &official, (&[], &[]))
                .is_err()
        );
        let mut twice = update("WERSJA DEMONSTRACYJNA");
        twice.added = vec![official[0].clone()];
        assert!(twice.apply("polski", "lo", &official, (&[], &[])).is_err());
        let mut fine = update("WERSJA DEMONSTRACYJNA");
        fine.removed = vec![official[0].code.clone()];
        let file = fine
            .apply("polski", "lo", &official, (&[], &[]))
            .expect("valid");
        assert_eq!(file.requirements.len(), official.len() - 1);
    }
}
