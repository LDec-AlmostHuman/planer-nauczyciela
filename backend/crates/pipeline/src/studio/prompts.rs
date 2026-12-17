//! Studio prompts (Polish). Pedagogy from the pilot teacher's assumptions: clear learning intentions and
//! success criteria (Hattie), concrete example -> name -> generalisation for new material, every
//! requirement introduced, practised, revised and checked, meaningful but limited student choice.

pub use super::prompts_material::material;
use catalog::pl;
use domain::studio::{DesignInput, Proposal, SourceText, StudioContext};

pub const SYSTEM: &str = "Jesteś doświadczonym polskim nauczycielem-metodykiem. Projektujesz pojedyncze lekcje \
dla polskich szkół (od szkoły podstawowej do szkół ponadpodstawowych i zawodowych), zgodne z podstawą programową \
i aktualną wiedzą o skutecznym uczeniu się. Stosujesz jasne cele i kryteria sukcesu, informację zwrotną, \
przy nowym materiale najpierw konkretny przykład, potem nazwę i uogólnienie, oraz ciąg przyczynowo-skutkowy. \
Dajesz uczniom ograniczony, znaczący wybór przy wspólnym celu i kryteriach. Każde wymaganie ma wprowadzenie, \
ćwiczenie, powtórkę i sposób sprawdzenia - samo pokazanie treści nie oznacza opanowania. Forma lekcji, przebieg \
i materiały wynikają z celu, poziomu klasy i warunków pracy; multimedia tylko wtedy, gdy pomagają. Rozróżniasz \
źródła: podstawa programowa określa wymagania, źródła nauczyciela dostarczają treści, uzupełnienia rozszerzają \
materiał - każde uzupełnienie oznaczasz pochodzeniem \"ai\". Gdy źródła nie wystarczają, piszesz o tym wprost \
w ostrzeżeniach. Nie wymyślasz danych osobowych uczniów. Piszesz poprawną polszczyzną, konkretnie. Odpowiadasz \
wyłącznie obiektem JSON zgodnym ze schematem.";

/// Phase 27: the teacher did not ask for references to culture.
const NO_CULTURE: &str = "Nauczyciel nie prosił o nawiązania do kultury i popkultury: nie dodawaj filmów, seriali, gier, \
książek ani ich bohaterów, jeśli nie są tematem tej lekcji. Przykłady bierz z przedmiotu, tematu i życia uczniów.\n";

/// Phase 27 (the pilot teacher's test 3: a Wall-E advertisement in a lesson on databases, "nie prosiłem o
/// to"): references to culture only when the teacher wants them - ticked, written in the request,
/// in this change's `note`, or approved with the proposal. Said in every material's prompt, not
/// only for the proposal's own field.
pub(super) fn culture_wanted(i: &DesignInput, approved: Option<&Proposal>, note: &str) -> bool {
    i.wants_culture()
        || approved.is_some_and(|p| !p.culture_refs.is_empty())
        || domain::studio::asks::culture(note)
}

/// The rule for a prompt: nothing when they are wanted.
pub(super) fn culture_rule(wanted: bool) -> &'static str {
    if wanted { "" } else { NO_CULTURE }
}

/// Phase 27: what they should be when the teacher does want them. The year plan's own rule has an
/// example from Polish lessons (the romantic hero), which a small model copied into others.
pub(super) const CULTURE: &str = "W polu culture_refs podaj 1-3 krótkie nawiązania do kultury i popkultury (film, serial, \
komiks, gra, muzyka, sztuka), które wprost łączą się z tematem tej lekcji i z tym przedmiotem. Podawaj tylko prawdziwe, \
znane dzieła.";

fn level(code: &str) -> &str {
    match code {
        "new" => "poznaje temat od początku",
        "basics" => "zna podstawy i potrzebuje ćwiczeń",
        "apply" => "stosuje wiedzę w projekcie lub problemie",
        "revise" => "powtarza materiał",
        "check" => "sprawdza opanowanie materiału",
        _ => "nie określono",
    }
}

/// Class, request and sources as a prompt block.
pub fn brief(c: &StudioContext, i: &DesignInput, sources: &[SourceText]) -> String {
    let mut s = format!(
        "Klasa: {}, klasa {}, przedmiot: {}{}{}\nTemat: {}\nCzas: {} minut\nEtap pracy z tematem: {}\n",
        pl::school_type(&c.school_type),
        c.grade,
        pl::class_subject(&c.subject, c.subject_name.as_deref()),
        c.qualification
            .as_deref()
            .map(|q| format!(", kwalifikacja {}", pl::qualification(q)))
            .unwrap_or_default(),
        if c.graduating {
            ", klasa kończąca naukę"
        } else {
            ""
        },
        i.topic.trim(),
        i.duration,
        level(&i.knowledge_level)
    );
    // Phase 20 (the pilot teacher: a worksheet for younger pupils in class 4): age, exam stage and level, the
    // teacher's own description of the class, the difficulty chosen in "Dostosuj".
    s.push_str(&pl::pupils_stage(&c.school_type, c.grade, c.graduating));
    if let Some(note) = c.class_note.as_deref().filter(|n| !n.trim().is_empty()) {
        s.push_str(&format!("Opis klasy od nauczyciela: {}\n", note.trim()));
    }
    let diff = pl::difficulty(i.settings.difficulty.as_deref().unwrap_or(""));
    if !diff.is_empty() {
        s.push_str(&format!("Poziom trudności zadań: {diff}\n"));
    }
    let p = &c.profile;
    if let Some(n) = p.students_count {
        s.push_str(&format!("Liczba uczniów: {n}\n"));
    }
    if !p.equipment.is_empty() {
        // Phase 20: Polish labels, not codes - the model copied "computers" into the scenario.
        let eq: Vec<&str> = p.equipment.iter().map(|e| pl::equipment(e)).collect();
        s.push_str(&format!("Wyposażenie sali: {}\n", eq.join(", ")));
    }
    if let Some(needs) = p.needs_note.as_deref().filter(|n| !n.trim().is_empty()) {
        s.push_str(&format!("Potrzeby klasy (anonimowo): {needs}\n"));
    }
    // Phase 16 (the pilot teacher): profile and scope steer the content; homework only when the teacher sets it.
    s.push_str(&crate::prompts::profile_facts(
        p.profile_kind.as_deref(),
        p.extended,
    ));
    let st = &i.settings;
    // Phase 21 (the pilot teacher): the teaching method - one of the list, or the teacher's own. Phase 24 A:
    // the list holds the former lesson forms too (one "Dostosuj" taxonomy).
    let method = st
        .method
        .as_deref()
        .map(str::trim)
        .filter(|m| !m.is_empty() && *m != "auto");
    // Phase 20 (the pilot teacher chose "odwrócona klasa" and got an ordinary lesson): the form is the
    // teacher's decision with its meaning, not a code "flipped" as a mere preference. A flipped
    // lesson needs its part before the lesson even when the teacher sets no homework.
    if !p.homework {
        s.push_str(if method == Some("flipped") {
            "Nauczyciel nie zadaje prac domowych - jedynym zadaniem poza lekcją jest krótkie zapoznanie się z materiałem przed lekcją (odwrócona klasa).\n"
        } else {
            "Nauczyciel nie zadaje prac domowych - nie planuj ich.\n"
        });
    }
    if let Some(m) = method {
        let (name, meaning) = pl::teaching_method(m);
        if meaning.is_empty() {
            s.push_str(&format!(
                "Metoda dydaktyczna nauczyciela (obowiązkowa): {name}. Przebieg lekcji musi wyraźnie ją pokazywać.\n"
            ));
        } else {
            s.push_str(&format!(
                "Metoda dydaktyczna wybrana przez nauczyciela (obowiązkowa): {name} - {meaning}. Przebieg lekcji musi wyraźnie ją pokazywać.\n"
            ));
        }
    }
    if let Some(ch) = st
        .check_type
        .as_deref()
        .filter(|c| !c.is_empty() && *c != "auto")
    {
        s.push_str(&format!("Sprawdzenie wiedzy: {}\n", pl::check_type(ch)));
    }
    if !st.exercise_types.is_empty() {
        let ex: Vec<&str> = st.exercise_types.iter().map(|e| pl::exercise(e)).collect();
        s.push_str(&format!("Preferowane ćwiczenia: {}\n", ex.join(", ")));
    }
    if !i.notes.trim().is_empty() {
        s.push_str(&format!(
            "Uwagi i pomysł nauczyciela:\n\"\"\"\n{}\n\"\"\"\n",
            i.notes.trim()
        ));
    }
    // 2026-11-10: the podstawa the class follows; requirement codes only from it. Phase 25: a
    // long list is narrowed to its headings and the requirements nearest the lesson - its dział
    // in the plan first, then those sharing the topic's and the notes' words.
    if !c.podstawa.is_empty() {
        let words = format!("{} {}", i.topic, i.notes);
        let focus = crate::prompts_podstawa::Focus {
            codes: &c.podstawa_focus,
            text: &words,
            outline: false,
        };
        let view = crate::prompts_podstawa::View::new(&c.podstawa, &c.podstawa_sections, focus);
        s.push_str(&view.block());
        // Phase 25 (Bielik 11B, 2026-12-11): without a count or the plan's own tags a small
        // model walked the shown list from the top - eleven codes for one lesson.
        let own: Vec<&str> = c
            .podstawa_lesson
            .iter()
            .filter(|code| c.podstawa.iter().any(|r| &r.code == *code))
            .map(String::as_str)
            .collect();
        let plan = if own.is_empty() {
            String::new()
        } else {
            format!(
                " W rozkładzie ta lekcja realizuje: {} - podaj przede wszystkim te wymagania.",
                own.join(", ")
            )
        };
        s.push_str(&format!(
            "W polu requirements podaj 1-3 wymagania, nad którymi lekcja naprawdę pracuje.{plan} {}\n",
            view.codes_rule()
        ));
    }
    // Phase 25 B3 (2026-12-12): the podstawa's reading lists, the items nearest the lesson and the
    // plan's reading of it.
    if !c.podstawa_readings.is_empty() {
        let words = format!("{} {}", i.topic, i.notes);
        s.push_str(&crate::prompts_readings::proposal_rule(
            &c.podstawa_readings,
            &words,
            c.lesson_reading.as_deref(),
        ));
    }
    s.push_str(match i.sources_mode.as_str() {
        "only_mine" => "Pracuj WYŁĄCZNIE na źródłach nauczyciela; nie dodawaj treści spoza nich - braki zgłoś w ostrzeżeniach.\n",
        _ => "Możesz zaproponować uzupełnienia spoza źródeł nauczyciela - oznacz je pochodzeniem \"ai\".\n",
    });
    if let Some(si) = &i.student_input {
        s.push_str(&student_voice(si));
    }
    // Phase 21: what the teacher answered to the assistant's questions before the proposal.
    let answered: Vec<_> = i
        .clarifications
        .iter()
        .filter(|c| !c.answer.trim().is_empty())
        .collect();
    if !answered.is_empty() {
        s.push_str(
            "Doprecyzowanie od nauczyciela (odpowiedzi na pytania asystenta) - uwzględnij je:\n",
        );
        for c in answered {
            s.push_str(&format!(
                "- {}\n  Odpowiedź: {}\n",
                c.question.trim(),
                c.answer.trim()
            ));
        }
    }
    for src in sources {
        s.push_str(&format!(
            "\nŹródło nauczyciela: {}\n\"\"\"\n{}\n\"\"\"\n",
            src.title, src.text
        ));
    }
    s
}

/// Instruction for each tweak kind.
pub fn tweak(kind: &str) -> &'static str {
    match kind {
        "simpler" => "Uprość lekcję: prostsze słownictwo, krótsze polecenia, mniej kroków.",
        "less" => "Zmniejsz ilość treści - zostaw to, co niezbędne do celu lekcji.",
        // Phase 20: the proposal has no examples field - say where the examples go.
        "more_examples" => {
            "Dodaj więcej konkretnych przykładów z życia uczniów - wpisz je w działania nauczyciela i uczniów w fazach lekcji oraz w opisy ćwiczeń."
        }
        "more_guidance" => {
            "Dodaj więcej prowadzenia przez nauczyciela: modelowanie, wspólne rozwiązywanie, wsparcie krok po kroku."
        }
        "change_exercise" => "Zaproponuj inne ćwiczenie główne w tej samej formie lekcji.",
        _ => "Zmień propozycję zgodnie z uwagą nauczyciela.",
    }
}

fn preference(code: &str) -> &str {
    match code {
        "examples" => "przykłady",
        "discussion" => "dyskusja",
        "group_work" => "praca w grupach",
        "visuals" => "schematy i obrazy",
        "practice_tasks" => "zadania do przećwiczenia",
        "short_explanations" => "krótkie wyjaśnienia",
        "own_pace" => "praca we własnym tempie",
        "real_life" => "odniesienia do życia",
        other => other,
    }
}

/// "Głos uczniów" block (Phase 11): anonymous summary of the class's questions and choices.
fn student_voice(si: &domain::studio::StudentInput) -> String {
    let mut s = format!(
        "\nGłos uczniów (anonimowo, {} odpowiedzi) - lekcja ma odpowiadać na ich pytania i uwzględniać wybory, \
w granicach wymagań i celu lekcji:\n",
        si.responses
    );
    for c in &si.options {
        s.push_str(&format!("- wybór: {} ({} głosów)\n", c.label, c.count));
    }
    for c in &si.preferences {
        s.push_str(&format!(
            "- pomaga im się uczyć: {} ({})\n",
            preference(&c.code),
            c.count
        ));
    }
    for q in si.questions.iter().take(30) {
        s.push_str(&format!("- pytanie ucznia: \"{q}\"\n"));
    }
    s
}
