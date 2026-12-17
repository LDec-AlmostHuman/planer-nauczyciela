//! Gateway context for a studio design: class data or quick-lesson fields, scrubbed sources.

use super::pii::scrub;
use db::studio::designs::Design;
use db::studio::sources::Source;
use domain::ClassData;
use domain::studio::{DesignInput, SourceText, StudioContext};

/// Maximum characters of one source sent to the gateway.
pub const SOURCE_CHARS: usize = 12_000;
/// Maximum characters of all sources together.
pub const SOURCES_TOTAL: usize = 30_000;

/// Context from the class (when the design has one) or from the quick-lesson fields.
/// A profile given in the request wins over the stored class profile.
pub fn studio_context(design: &Design, class: Option<&ClassData>) -> Option<StudioContext> {
    let i = &design.input;
    let mut profile = i
        .profile
        .clone()
        .or_else(|| class.and_then(|c| c.studio_profile.clone()))
        .unwrap_or_default();
    profile.needs_note = profile.needs_note.as_deref().map(scrub);
    // Phase 24 B: the profile and the qualification may be the teacher's own words.
    profile.profile_kind = profile.profile_kind.as_deref().map(scrub);
    match class {
        Some(c) => Some(StudioContext {
            subject: c.input.subject.clone(),
            subject_name: c.input.subject_name.as_deref().map(scrub),
            school_type: c.input.school_type.clone(),
            grade: c.input.grade,
            qualification: c.input.qualification.as_deref().map(scrub),
            graduating: c.input.graduating,
            profile,
            // Filled by the studio job from the database (`api::podstawa::for_class`).
            podstawa: Vec::new(),
            podstawa_sections: Vec::new(),
            podstawa_readings: Vec::new(),
            podstawa_focus: Vec::new(),
            podstawa_lesson: Vec::new(),
            lesson_reading: None,
            class_note: c
                .input
                .profile
                .as_deref()
                .filter(|p| !p.trim().is_empty())
                .map(scrub),
        }),
        None => Some(StudioContext {
            subject: i.subject.clone()?,
            subject_name: None,
            school_type: i.school_type.clone()?,
            grade: i.grade?,
            qualification: None,
            graduating: false,
            profile,
            podstawa: Vec::new(),
            podstawa_sections: Vec::new(),
            podstawa_readings: Vec::new(),
            podstawa_focus: Vec::new(),
            podstawa_lesson: Vec::new(),
            lesson_reading: None,
            class_note: None,
        }),
    }
}

/// Teacher's request with free text scrubbed of personal identifiers.
pub fn scrubbed_input(i: &DesignInput) -> DesignInput {
    let mut out = i.clone();
    out.topic = scrub(&i.topic);
    out.notes = scrub(&i.notes);
    // Phase 21: the teacher's answers to the assistant's questions are free text too.
    for c in &mut out.clarifications {
        c.answer = scrub(&c.answer);
    }
    out
}

/// Sources as text for the generator: links are references only (never fetched), text is
/// scrubbed and cut to the per-source and total limits.
pub fn source_texts(sources: &[Source]) -> Vec<SourceText> {
    let mut left = SOURCES_TOTAL;
    let mut out = Vec::new();
    for s in sources {
        let raw = match (s.kind.as_str(), &s.url) {
            ("link", Some(url)) => {
                format!("Odnośnik podany przez nauczyciela (nie pobrano treści): {url}")
            }
            _ => s.content.clone().unwrap_or_default(),
        };
        let take = SOURCE_CHARS.min(left);
        if take == 0 {
            break;
        }
        let text: String = scrub(&raw).chars().take(take).collect();
        left -= text.chars().count();
        out.push(SourceText {
            title: s.title.clone(),
            text,
        });
    }
    out
}
