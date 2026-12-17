//! Podstawa import (used by `portalctl import-podstawa`): load a podstawa programowa document converted from the official text
//! (JSON), compare it with the previous version of the same subject and school type, and notify
//! every programme of such classes about the change (Phase 10). Nothing is generated here: the
//! file must be checked against the official document before it is imported.
//! Also the document a class follows and its part used in generation (2026-11-10).

use anyhow::{Context, Result, ensure};
use domain::plan::curriculum::{
    CurriculumFile, OfficialRequirement, Section, diff, is_demo, same_reading,
};
use serde_json::json;
use std::collections::HashSet;

/// Validate, import and notify. Returns the number of notifications created.
pub async fn import(pool: &db::Db, text: &str) -> Result<usize> {
    let f: CurriculumFile = serde_json::from_str(text).context("podstawa JSON")?;
    for t in f.school_types() {
        // Phase 25 stage 4a: or a document school type of its own (the old primary text) - and
        // not szkoła podstawowa dla dorosłych, whose classes follow the two primary texts.
        ensure!(
            catalog::primary::is_document_school_type(t),
            "unknown school type {t}"
        );
        // Phase 25 stage 3b: a subject with variants is stored per variant (`jezyk_obcy.iii20`);
        // stage 3c: the variants of its school type (`jezyk_obcy.bs21` only in branżowa II).
        ensure!(
            catalog::variants::is_podstawa_subject(&f.subject, t),
            "unknown subject {} for {t}",
            f.subject
        );
    }
    ensure!(
        !f.version.trim().is_empty() && !f.title.trim().is_empty(),
        "version and title are required"
    );
    ensure!(
        f.source_url.starts_with("https://"),
        "source_url must be the https address of the official text"
    );
    ensure!(!f.requirements.is_empty(), "no requirements");
    let mut codes = HashSet::new();
    for r in &f.requirements {
        ensure!(
            !r.code.trim().is_empty() && !r.text.trim().is_empty(),
            "empty code or text"
        );
        ensure!(codes.insert(r.code.as_str()), "duplicate code {}", r.code);
        // Phase 25 B2: only the act's own words for an optional requirement.
        if let Some(word) = &r.optional {
            ensure!(
                domain::plan::curriculum::OPTIONAL_WORDS.contains(&word.as_str()),
                "{}: optional must be one of {:?}",
                r.code,
                domain::plan::curriculum::OPTIONAL_WORDS
            );
        }
    }
    for c in &f.corrected {
        ensure!(codes.contains(c.as_str()), "corrected: no requirement {c}");
    }
    // Phase 25 B3: reading lists a lesson can link to - codes once each, every item under its
    // group, and a catalogue link only to a catalogue reading.
    domain::plan::readings::check(&f.readings).map_err(anyhow::Error::msg)?;
    for i in f.readings.iter().flat_map(|g| &g.items) {
        if let Some(c) = &i.catalog {
            ensure!(
                catalog::readings::reading(c).is_some(),
                "{}: catalog {c} is no catalogue reading",
                i.code
            );
        }
    }
    // Phase 25: one annex can serve several school types (liceum, liceum dla dorosłych,
    // technikum) - one document per type, as classes look their document up by type.
    let mut notified = 0;
    for t in f.school_types() {
        notified += import_one(pool, &f.for_school_type(t)).await?;
    }
    Ok(notified)
}

/// Import one school type's document and notify its classes.
async fn import_one(pool: &db::Db, f: &CurriculumFile) -> Result<usize> {
    let mut tx = db::system_tx(pool).await?;
    // Re-running a seed or kit setup loads the same file again (2026-11-10, official technik
    // reklamy podstawa): the same text is a no-op, a different text needs its own version label.
    if let Some(doc) =
        db::curriculum::by_version(&mut tx, &f.subject, &f.school_type, &f.version).await?
    {
        let loaded = db::curriculum::requirements(&mut tx, doc.id).await?;
        let d = diff(&loaded, &f.requirements);
        // Stage 4c: or a correction of the reading the file names (`corrected`).
        let read_again = |c: &domain::plan::curriculum::Changed| {
            same_reading(&c.old, &c.new) || f.corrected.contains(&c.code)
        };
        ensure!(
            d.removed.is_empty() && d.changed.iter().all(read_again),
            "version {} is already loaded with a different text - give it a new version label",
            f.version
        );
        let mut done = Vec::new();
        // Phase 25 (2026-12-11): the same text typeset better (chemia's CaCO3 -> CaCO₃, a3 ->
        // a³) is corrected in place. The official text did not change, so no class is told it
        // did; lessons tag codes, not texts.
        if !d.changed.is_empty() {
            let texts: Vec<(String, String)> = d
                .changed
                .iter()
                .map(|c| (c.code.clone(), c.new.clone()))
                .collect();
            db::curriculum::set_texts(&mut tx, doc.id, &texts).await?;
            let codes: Vec<&str> = d.changed.iter().map(|c| c.code.as_str()).collect();
            done.push(format!("its text corrected ({})", codes.join(", ")));
        }
        // Stage 3a (2026-12-11): a requirement the first reading missed is added in place
        // (muzyka I.1, a point printed as a sentence of its own, had been kept as a heading).
        // The official text did not change and no lesson tags a code that was not there, so no
        // class is told of an update; a requirement removed or reworded still needs its own
        // version label.
        if !d.added.is_empty() {
            db::curriculum::add_requirements(&mut tx, doc.id, &d.added).await?;
            let codes: Vec<&str> = d.added.iter().map(|r| r.code.as_str()).collect();
            done.push(format!(
                "its missing requirements added ({})",
                codes.join(", ")
            ));
        }
        // Phase 25 B2 (2026-12-12): optional marks set after the document was loaded (fizyka's
        // "Wymaganie fakultatywne", the "Wymagania do wyboru" lists). Not a change of the
        // official text, so no class is told of an update.
        let marks: Vec<(String, Option<String>)> = f
            .requirements
            .iter()
            .filter(|r| {
                loaded
                    .iter()
                    .find(|l| l.code == r.code)
                    .is_some_and(|l| l.optional != r.optional)
            })
            .map(|r| (r.code.clone(), r.optional.clone()))
            .collect();
        if !marks.is_empty() {
            db::curriculum::set_optional(&mut tx, doc.id, &marks).await?;
            done.push(format!("{} optional marks updated", marks.len()));
        }
        // Phase 25: headings converted after the document was loaded are added, and whether
        // its zakres rozszerzony stands alone; they are not requirements, so no class's tags
        // change.
        if (doc.sections != f.sections && !f.sections.is_empty())
            || doc.extended_standalone != f.extended_standalone
        {
            db::curriculum::set_sections(&mut tx, doc.id, &f.sections, f.extended_standalone)
                .await?;
            done.push("its headings updated".to_string());
        }
        // Phase 25 B3 (2026-12-12): reading lists read after the document was loaded; they are
        // not requirements, so no class's tags change and no class is told of an update.
        if doc.readings != f.readings {
            db::curriculum::set_readings(&mut tx, doc.id, &f.readings).await?;
            done.push("its reading lists updated".to_string());
        }
        if done.is_empty() {
            done.push("nothing to do".to_string());
        } else {
            tx.commit().await?;
        }
        println!(
            "podstawa {} {} {} already loaded, {}",
            f.subject,
            f.school_type,
            f.version,
            done.join("; ")
        );
        return Ok(0);
    }
    let previous = db::curriculum::latest(&mut tx, &f.subject, &f.school_type, None).await?;
    let id = db::curriculum::import(&mut tx, f)
        .await
        .context("import (is this version already loaded?)")?;
    let mut notified = 0;
    // Phase 25: an invented demo version and an official text are not versions of each other -
    // the demo class keeps its demo update, and no class is told the official text "changed"
    // a demo one.
    let previous = previous.filter(|p| is_demo(&p.title) == is_demo(&f.title));
    if let Some(prev) = previous {
        let old = db::curriculum::requirements(&mut tx, prev.id).await?;
        let d = diff(&old, &f.requirements);
        if !d.is_empty() {
            let touched = d.touched();
            // Phase 25 stage 3b: the classes whose subject and variant lead to this document;
            // stage 4a: in szkoła podstawowa their grade and school year too (its two texts and
            // class bands, `catalog::primary`); stage 4b: edukacja wczesnoszkolna's are classes
            // I-III of any subject.
            let subjects = catalog::primary::following_subjects(&f.subject);
            let types = catalog::primary::class_school_types(&f.school_type);
            let following = db::curriculum::programmes_for(&mut tx, &subjects, &types)
                .await?
                .into_iter()
                .filter(|p| {
                    catalog::primary::document(
                        &p.subject,
                        &p.school_type,
                        p.grade,
                        &p.school_year,
                        p.variant.as_deref(),
                    ) == (f.school_type.clone(), f.subject.clone())
                })
                .map(|p| (p.programme_id, p.school_id));
            for (programme_id, school_id) in following {
                let affected = affected(&db::lessons::list(&mut tx, programme_id).await?, &touched);
                db::curriculum_updates::add_update(
                    &mut tx,
                    school_id,
                    programme_id,
                    id,
                    &serde_json::to_value(&d)?,
                    &json!(affected),
                )
                .await?;
                notified += 1;
            }
        }
    }
    db::audit::record(&mut tx, None, None, "podstawa_imported", json!({ "subject": f.subject, "school_type": f.school_type, "version": f.version, "notified": notified })).await?;
    tx.commit().await?;
    println!(
        "podstawa {} {} {} imported ({} requirements), {notified} programmes notified",
        f.subject,
        f.school_type,
        f.version,
        f.requirements.len()
    );
    Ok(notified)
}

/// Lessons whose requirement tags use changed or removed codes: `[{seq, topic, codes}]`.
pub fn affected(lessons: &[db::lessons::Lesson], touched: &[&str]) -> Vec<serde_json::Value> {
    lessons
        .iter()
        .filter_map(|l| {
            let codes: Vec<String> = l
                .requirements
                .iter()
                .filter_map(|r| r.code.clone())
                .filter(|c| touched.contains(&c.as_str()))
                .collect();
            (!codes.is_empty()).then(|| json!({ "seq": l.seq, "topic": l.topic, "codes": codes }))
        })
        .collect()
}

/// What the podstawa is looked up for: a class, or a quick studio lesson without one.
#[derive(Clone, Copy)]
pub struct Target<'a> {
    /// Subject code.
    pub subject: &'a str,
    /// School type code.
    pub school_type: &'a str,
    /// Approved version (none: the newest loaded document).
    pub version: Option<&'a str>,
    /// Vocational qualification (only its codes are used when the document has them).
    pub qualification: Option<&'a str>,
    /// The subject is taught in zakres rozszerzony (the class profile card): its `ZR` codes too.
    pub extended: bool,
    /// Phase 25 stage 3b: the official variant of the subject's podstawa (`catalog::variants`).
    pub variant: Option<&'a str>,
    /// Phase 25 stage 4a: the grade and school year ("2026/2027") - in szkoła podstawowa they
    /// decide the text and the class band (`catalog::primary`).
    pub grade: u8,
    /// School year id.
    pub school_year: &'a str,
    /// Phase 25 B4: the działy the class covers this school year (`domain::plan::dzialy`); empty:
    /// every dział.
    pub dzialy: &'a [String],
}

impl Target<'_> {
    /// The key of the document it follows, whatever the version: "lo/historia", "sp/polski.iv-vi"
    /// (Phase 25 B4: a choice of działy holds for this document only).
    pub fn document_key(&self) -> String {
        let (text, subject) = catalog::primary::document(
            self.subject,
            self.school_type,
            self.grade,
            self.school_year,
            self.variant,
        );
        format!("{text}/{subject}")
    }
}

impl<'a> From<&'a domain::ClassData> for Target<'a> {
    fn from(c: &'a domain::ClassData) -> Self {
        let t = Target {
            subject: &c.input.subject,
            school_type: &c.input.school_type,
            version: c.input.curriculum_version.as_deref(),
            qualification: c.input.qualification.as_deref(),
            extended: c.studio_profile.as_ref().is_some_and(|p| p.extended),
            variant: c.input.variant.as_deref(),
            grade: c.input.grade,
            school_year: &c.input.school_year,
            dzialy: &[],
        };
        // Phase 25 B4: the choice counts while the class follows the document it was made for.
        let dzialy = c
            .dzialy
            .as_ref()
            .map_or(&[][..], |d| d.for_document(&t.document_key()));
        Target { dzialy, ..t }
    }
}

/// The document a class follows: its approved version, else the newest one.
pub async fn document_for(
    conn: &mut db::Tx,
    t: &Target<'_>,
) -> Result<Option<db::curriculum::Document>, db::DbError> {
    // Phase 25 stage 3b: a subject with variants follows its variant's document; stage 4a: in
    // szkoła podstawowa the text and class band of its grade and year.
    let (text, subject) =
        catalog::primary::document(t.subject, t.school_type, t.grade, t.school_year, t.variant);
    match t.version {
        Some(v) => db::curriculum::by_version(conn, &subject, &text, v).await,
        None => db::curriculum::latest(conn, &subject, &text, None).await,
    }
}

/// The class's part of its podstawa for the prompts and code checks; empty when none is loaded.
pub async fn for_class(
    conn: &mut db::Tx,
    t: &Target<'_>,
) -> Result<Vec<OfficialRequirement>, db::DbError> {
    Ok(class_podstawa(conn, t).await?.0)
}

/// The class's part of its podstawa and the official headings over it (Phase 25: a long list is
/// narrowed in the prompts to these headings; a basic class of biologia gets none of the zakres
/// rozszerzony's own działy); both empty when none is loaded.
pub async fn class_podstawa(
    conn: &mut db::Tx,
    t: &Target<'_>,
) -> Result<(Vec<OfficialRequirement>, Vec<Section>), db::DbError> {
    let Some(d) = document_for(conn, t).await? else {
        return Ok((Vec::new(), Vec::new()));
    };
    let list = domain::plan::official::for_class(
        &db::curriculum::requirements(conn, d.id).await?,
        t.qualification,
        t.extended,
        d.extended_standalone,
    );
    let sections = domain::plan::official::sections_for_class(&d.sections, &list);
    // Phase 25 B4: the year plan, the requirements map and the studio see this year's działy.
    Ok(domain::plan::dzialy::this_year(list, sections, t.dzialy))
}

/// The class's part of its podstawa with every dział (Phase 25 B4): a lesson's tags may come from
/// any of them - the teacher picks them by hand.
pub async fn whole_for_class(
    conn: &mut db::Tx,
    t: &Target<'_>,
) -> Result<Vec<OfficialRequirement>, db::DbError> {
    for_class(conn, &Target { dzialy: &[], ..*t }).await
}

/// The class's part of its podstawa's reading lists (Phase 25 B3, 2026-12-12) - for an extended
/// class the zakres rozszerzony's too, as its requirements; empty when none is loaded or the
/// subject has none.
pub async fn class_readings(
    conn: &mut db::Tx,
    t: &Target<'_>,
) -> Result<Vec<domain::plan::readings::ReadingGroup>, db::DbError> {
    Ok(match document_for(conn, t).await? {
        Some(d) => {
            domain::plan::readings::for_class(&d.readings, t.extended, d.extended_standalone)
        }
        None => Vec::new(),
    })
}

/// Requirement codes of a plan lesson (Phase 25): its own, and its dział's - the lesson's own
/// first, then the other lessons' in plan order, each once; both empty when the lesson is gone.
pub async fn lesson_codes(
    conn: &mut db::Tx,
    lesson_id: uuid::Uuid,
) -> Result<(Vec<String>, Vec<String>), db::DbError> {
    let Some(lesson) = db::lessons::get(conn, lesson_id).await? else {
        return Ok((Vec::new(), Vec::new()));
    };
    let own: Vec<String> = lesson
        .requirements
        .iter()
        .filter_map(|r| r.code.clone())
        .collect();
    let unit = db::lessons::list(conn, lesson.programme_id).await?;
    let mut codes: Vec<String> = Vec::new();
    let others = unit
        .iter()
        .filter(|l| l.unit_index == lesson.unit_index && l.id != lesson.id);
    for l in std::iter::once(&lesson).chain(others) {
        for c in l.requirements.iter().filter_map(|r| r.code.as_ref()) {
            if !codes.contains(c) {
                codes.push(c.clone());
            }
        }
    }
    Ok((own, codes))
}
