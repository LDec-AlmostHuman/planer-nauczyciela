//! Stages of the matched requirements (2026-11-10): a code's first lesson in the unit introduces
//! it, later lessons practise it, and the unit's test lesson checks every requirement the unit
//! worked on so far (at most `CHECK_MAX`).

use domain::plan::LessonRequirement;
use domain::plan::curriculum::OfficialRequirement;

/// Most requirements a test lesson checks (a lesson holds at most 6 tags).
const CHECK_MAX: usize = 6;

/// Requirement tags with stages from the order of the lessons (see the module note).
pub fn tags(
    topics: &[String],
    codes: &[Vec<String>],
    official: &[OfficialRequirement],
) -> Vec<Vec<LessonRequirement>> {
    let text = |code: &str| {
        official
            .iter()
            .find(|o| o.code == code)
            .map(|o| o.text.chars().take(300).collect::<String>())
            .unwrap_or_default()
    };
    let tag = |code: &str, stage: &str| LessonRequirement {
        code: Some(code.to_string()),
        text: text(code),
        stage: stage.into(),
    };
    let mut seen: Vec<String> = Vec::new();
    topics
        .iter()
        .zip(codes)
        .map(|(topic, mine)| {
            let test = domain::rozklad_import::checkpoint(topic) == Some("test");
            let mut out: Vec<LessonRequirement> = Vec::new();
            if test {
                // The test checks what the unit worked on so far, and its own matches.
                let mut all: Vec<String> = seen.clone();
                all.extend(mine.iter().filter(|c| !seen.contains(c)).cloned());
                out.extend(all.iter().take(CHECK_MAX).map(|c| tag(c, "check")));
            } else {
                for c in mine {
                    out.push(tag(
                        c,
                        if seen.contains(c) {
                            "practice"
                        } else {
                            "introduce"
                        },
                    ));
                }
            }
            for c in mine {
                if !seen.contains(c) {
                    seen.push(c.clone());
                }
            }
            out
        })
        .collect()
}
