//! Prompt texts (Polish) and JSON schemas.

use catalog::pl as labels;
use domain::generation::{ClassContext, Outline, Unit};

pub const SYSTEM: &str = "Jesteś doświadczonym polskim nauczycielem-metodykiem i autorem programów nauczania. \
Projektujesz realistyczne, zgodne z podstawą programową i wymaganiami egzaminacyjnymi (matura, egzamin \
ósmoklasisty, egzamin zawodowy CKE) rozkłady materiału dla polskich szkół. Piszesz poprawną polszczyzną, \
konkretnie i praktycznie, tak aby nauczyciel mógł od razu pracować. Nie wymyślasz danych osobowych, \
nazwisk uczniów ani ocen. Nie kopiujesz dosłownie arkuszy CKE ani podręczników - tworzysz własne treści. \
Odpowiadasz wyłącznie obiektem JSON zgodnym z podanym schematem.";

/// Class facts block shared by all prompts. Phase 25: a long podstawa is narrowed to its headings
/// and the requirements nearest the task's words (`prompts_podstawa::View`).
pub fn class_facts(c: &ClassContext, task_words: &str) -> String {
    format!(
        "{}{}",
        base_facts(c),
        podstawa_view(c, task_words, false).block()
    )
}

/// The class facts with the whole podstawa list - for the teacher's own chat (Phase 25), whose
/// model has room for it.
pub fn class_facts_full(c: &ClassContext) -> String {
    format!(
        "{}{}",
        base_facts(c),
        crate::prompts_podstawa::block(&c.podstawa)
    )
}

/// The podstawa as a local model's prompt shows it (Phase 25).
fn podstawa_view<'a>(
    c: &'a ClassContext,
    task_words: &'a str,
    outline: bool,
) -> crate::prompts_podstawa::View<'a> {
    let focus = crate::prompts_podstawa::Focus {
        codes: &[],
        text: task_words,
        outline,
    };
    crate::prompts_podstawa::View::new(&c.podstawa, &c.podstawa_sections, focus)
        .this_year(c.podstawa_this_year)
}

/// Class facts without the podstawa list (lessons are written first; the requirements are
/// matched to the whole unit afterwards, `requirements_map`).
pub fn base_facts(c: &ClassContext) -> String {
    let unit = if c.period_kind == "zjazd" {
        "zjazdów"
    } else {
        "tygodni nauki"
    };
    let periods = c.slot_periods.last().copied().unwrap_or(0);
    // Phase 22: a class without a timetable has hours, not weeks.
    let count = if periods == 0 {
        format!("- Liczba godzin lekcyjnych: {}\n", c.total())
    } else {
        format!("- Liczba lekcji: {} w {periods} {unit}\n", c.total())
    };
    let mut s = format!(
        "- Typ szkoły: {}\n- Forma: {}\n- Klasa: {}\n- Przedmiot: {}\n- Rok szkolny: {}{}\n- Zajęcia od {} do {}\n{count}",
        labels::school_type(&c.school_type),
        labels::study_form(&c.study_form),
        c.grade,
        labels::class_subject(&c.subject, c.subject_name.as_deref()),
        c.school_year,
        if c.graduating {
            " (klasa maturalna / kończąca naukę)"
        } else {
            ""
        },
        c.first_date.format("%d.%m.%Y"),
        c.last_date.format("%d.%m.%Y"),
    );
    if let Some(q) = &c.qualification {
        s.push_str(&format!(
            "- Kwalifikacja zawodowa: {}\n",
            labels::qualification(q)
        ));
    }
    if let Some(p) = c.profile.as_deref().filter(|p| !p.trim().is_empty()) {
        s.push_str(&format!("- Profil / uwagi: {p}\n"));
    }
    s.push_str(&profile_facts(c.profile_kind.as_deref(), c.extended));
    s
}

/// Class profile and scope (Phase 16, the pilot teacher): the AI fits the scope and examples to the profile.
pub fn profile_facts(kind: Option<&str>, extended: bool) -> String {
    let mut s = String::new();
    if let Some(k) = kind.filter(|k| !k.is_empty()) {
        s.push_str(&format!(
            "- Profil klasy: {} - dobieraj przykłady, konteksty i akcenty do tego profilu\n",
            labels::class_profile(k)
        ));
    }
    s.push_str(if extended {
        "- Zakres przedmiotu: rozszerzony - uwzględnij wymagania i treści zakresu rozszerzonego\n"
    } else {
        "- Zakres przedmiotu: podstawowy\n"
    });
    s
}

/// What the lessons prompt asks for besides the topic, goals and course (Phase 16).
pub fn lesson_extras(c: &ClassContext) -> &'static str {
    if c.homework {
        "Dodaj krótką pracę domową tylko wtedy, gdy jest potrzebna. "
    } else {
        "Nie zadawaj pracy domowej (pole homework ustaw na null). "
    }
}

/// Culture references (Phase 16, the pilot teacher: e.g. the romantic hero in pop culture - Batman, Frodo).
/// Phase 27: his example left the prompt - it is a Polish lesson's, and other subjects got it too.
pub const CULTURE_REFS: &str = "W polu culture_refs podaj 1-3 krótkie nawiązania do kultury i popkultury, \
które wprost łączą się z tematem i przedmiotem lekcji i pomogą uczniom połączyć temat z tym, co znają (film, serial, komiks, \
gra, muzyka, sztuka). Gdy nic nie pasuje do tematu, zostaw pole puste. Podawaj tylko prawdziwe, znane dzieła. ";

/// Phase 17: the rhythm of checkpoint lessons follows the pilot teacher's real rozkład (about 30% of hours).
pub fn outline_user(c: &ClassContext, prompt: &str) -> String {
    // Phase 25: the year plan sees every dział of a long podstawa (historia) to choose its part.
    let view = podstawa_view(c, prompt, true);
    let facts = format!("{}{}", base_facts(c), view.block());
    format!(
        "Przygotuj roczny plan (rozkład materiału) dla klasy:\n{}\nPolecenie nauczyciela:\n\"\"\"\n{}\n\"\"\"\n\n\
Wymagania:\n- Podziel rok na 6-14 działów w logicznej kolejności.\n- Suma pól \"lessons\" musi wynosić dokładnie {}.\n\
- Rytm pracy: po każdym bloku nowych treści lekcje \"Ćwiczenia\", \
\"Utrwalenie wiadomości\" i \"Zaliczenie\", a w razie potrzeby \"Omówienie zaliczenia\" - razem ok. 25-30% lekcji; \
przed egzaminem zaplanuj blok powtórkowy.\n\
- Działy zakończ kamieniem milowym tam, gdzie ma to sens (test, projekt, prezentacja, egzamin próbny).\n\
- Cele działów formułuj krótko, z perspektywy ucznia.{}",
        facts,
        prompt.trim(),
        c.total(),
        view.outline_rule(),
    )
}

/// Lessons prompt for one part of a unit (2026-11-10: parts of a few lessons, `lessons_run`).
pub fn lessons_user(
    c: &ClassContext,
    prompt: &str,
    outline: &Outline,
    unit: &Unit,
    part: &crate::lessons_run::Part,
) -> String {
    let neighbours: Vec<String> = outline
        .units
        .iter()
        .map(|u| {
            format!(
                "{}{}. {} ({} lekcji)",
                if u.index == unit.index { "-> " } else { "   " },
                u.index,
                u.title,
                u.lessons
            )
        })
        .collect();
    format!(
        "Klasa:\n{}\nPolecenie nauczyciela:\n\"\"\"\n{}\n\"\"\"\n\nPlan roku:\n{}\n\n\
{}\nCele działu: {}\n{}\
Dla każdej lekcji podaj: temat i 2-4 cele operacyjne (\"Uczeń ...\"). {}{}{}{}\
Lekcje mają tworzyć spójną całość i nie powtarzać tematów.{}{}",
        base_facts(c),
        prompt.trim(),
        neighbours.join("\n"),
        crate::lessons_run::task_line(unit, part),
        unit.goals.join("; "),
        unit.milestone
            .as_ref()
            .filter(|_| crate::lessons_run::ends_unit(unit, part))
            .map(|m| format!("Ostatnia lekcja działu: {} ({}).\n", m.title, m.kind))
            .unwrap_or_default(),
        crate::lesson_steps::STEPS_RULE,
        crate::lesson_steps::CONTINUES_RULE,
        lesson_extras(c),
        CULTURE_REFS,
        requirements_rule(c),
        readings_hint(c, &format!("{} {}", unit.title, unit.goals.join(" "))),
    )
}

/// Without a podstawa the model tags the requirements itself; with one they are matched to the
/// whole unit afterwards (`requirements_map`), so the lessons prompt says nothing about them.
fn requirements_rule(c: &ClassContext) -> String {
    if !c.podstawa.is_empty() {
        return String::new();
    }
    requirements_inline(c)
}

/// The rule of the `requirements` field (Phase 22, B5: also the chat's, which tags the
/// requirements in the same answer - one prompt to copy has no separate requirements map).
pub(crate) fn requirements_inline(c: &ClassContext) -> String {
    format!(
        "\nW polu requirements podaj 1-3 wymagania podstawy programowej, nad którymi pracuje lekcja, z etapem: \
introduce (wprowadzenie), practice (ćwiczenie) lub check (sprawdzenie). Każde wymaganie działu ma mieć \
wprowadzenie, ćwiczenie i sprawdzenie. {}",
        crate::prompts_podstawa::codes_rule(&c.podstawa)
    )
}

/// The readings the model may attach to lessons (field `reading`): Phase 25 B3, the class's
/// podstawa's reading lists, the items nearest `words` (the dział's title and goals) among the
/// others; without lists, for Polish classes the catalogue's readings as before.
pub(crate) fn readings_hint(c: &ClassContext, words: &str) -> String {
    if !c.podstawa_readings.is_empty() {
        return crate::prompts_readings::plan_rule(&c.podstawa_readings, words);
    }
    if c.subject != "polski" {
        return "\nPole \"reading\" ustaw na null.".into();
    }
    let list: Vec<String> = catalog::readings::READINGS
        .iter()
        .map(|r| format!("{} = {} ({}, {})", r.code, r.title, r.author, r.year))
        .collect();
    format!(
        "\nJeśli lekcja dotyczy jednej z lektur z listy, wpisz jej kod w polu \"reading\", w przeciwnym razie null:\n{}",
        list.join("\n")
    )
}
