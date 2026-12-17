//! Polish names for codes, used in generated documents and prompts. UI labels live in the
//! frontend `translations.ts`; documents are Polish by design.

/// Polish label.
pub fn subject(code: &str) -> &str {
    match code {
        "polski" => "język polski",
        "angielski" => "język angielski",
        "niemiecki" => "język niemiecki",
        "francuski" => "język francuski",
        "hiszpanski" => "język hiszpański",
        "rosyjski" => "język rosyjski",
        "wloski" => "język włoski",
        "matematyka" => "matematyka",
        "fizyka" => "fizyka",
        "historia" => "historia",
        "biologia" => "biologia",
        "chemia" => "chemia",
        "geografia" => "geografia",
        "informatyka" => "informatyka",
        "biznes_zarzadzanie" => "biznes i zarządzanie",
        "lacinski" => "język łaciński",
        "lacinski_antyk" => "język łaciński i kultura antyczna",
        "filozofia" => "filozofia",
        "wos" => "wiedza o społeczeństwie",
        "edukacja_obywatelska" => "edukacja obywatelska",
        "muzyka" => "muzyka",
        "plastyka" => "plastyka",
        "historia_muzyki" => "historia muzyki",
        "historia_tanca" => "historia tańca",
        "historia_sztuki" => "historia sztuki",
        "wf" => "wychowanie fizyczne",
        "edb" => "edukacja dla bezpieczeństwa",
        "edukacja_zdrowotna" => "edukacja zdrowotna",
        "zdrowie_seksualne" => "edukacja zdrowotna - zdrowie seksualne",
        "etyka" => "etyka",
        "jezyk_mniejszosci" => "język mniejszości narodowej lub etnicznej",
        "kaszubski" => "język regionalny - język kaszubski",
        "przysposobienie_pdp" => "kształcenie ogólne w szkole przysposabiającej do pracy",
        "przyroda" => "przyroda",
        "zajecia_praktyczno_techniczne" => "zajęcia praktyczno-techniczne",
        "ksztalcenie_obronne" => "kształcenie obronne",
        "edukacja_wczesnoszkolna" => "edukacja wczesnoszkolna",
        "technika" => "technika",
        "ksztalcenie_spec_sp" => "kształcenie ogólne - wszystkie zajęcia",
        "porozumiewanie_sie" => "porozumiewanie się",
        "edukacja_srodowiskowa" => "edukacja środowiskowa",
        "edukacja_spoleczna" => "edukacja społeczna",
        "edukacja_osobista_zdrowotna" => "edukacja osobista i zdrowotna",
        "edukacja_artystyczna" => "edukacja artystyczna",
        "marketing_reklama" => "marketing i reklama",
        _ => "przedmiot ogólny",
    }
}

/// Phase 21 (the pilot teacher: "Przedmiot – tu nauczyciel wpisuje"): the subject as the teacher named it,
/// else the catalog name of the code.
pub fn class_subject<'a>(code: &'a str, name: Option<&'a str>) -> &'a str {
    name.map(str::trim)
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| subject(code))
}

/// Polish label.
pub fn school_type(code: &str) -> &str {
    match code {
        "sp" => "szkoła podstawowa",
        "sp_dor" => "szkoła podstawowa dla dorosłych",
        "spec_sp" => {
            "szkoła podstawowa - uczniowie z niepełnosprawnością intelektualną w stopniu umiarkowanym lub znacznym"
        }
        "lo" => "liceum ogólnokształcące",
        "lo_dor" => "liceum ogólnokształcące dla dorosłych",
        "technikum" => "technikum",
        "bs1" => "branżowa szkoła I stopnia",
        "bs2" => "branżowa szkoła II stopnia",
        "policealna" => "szkoła policealna",
        "kkz" => "kwalifikacyjny kurs zawodowy",
        "spec_pdp" => "szkoła specjalna przysposabiająca do pracy",
        _ => "szkoła",
    }
}

/// Polish label.
pub fn study_form(code: &str) -> &str {
    match code {
        "wieczorowa" => "wieczorowa",
        "zaoczna" => "zaoczna (zjazdy)",
        _ => "dzienna",
    }
}

/// Polish label.
pub fn qualification(code: &str) -> &str {
    match code {
        "pgf07" => "PGF.07 Wykonywanie przekazu reklamowego (zawód technik reklamy 333907)",
        "pgf08" => "PGF.08 Zarządzanie kampanią reklamową (zawód technik reklamy 333907)",
        "han01" => "HAN.01 Prowadzenie sprzedaży (technik handlowiec 522305, sprzedawca)",
        "han02" => "HAN.02 Prowadzenie działań handlowych (technik handlowiec 522305)",
        // Phase 24 B: "inna (wpisz)" - the teacher's own name, as written.
        other => other,
    }
}

/// Milestone kind label.
pub fn milestone(kind: &str) -> &str {
    match kind {
        "test" => "sprawdzian",
        "project" => "projekt",
        "mock_exam" => "egzamin próbny",
        "presentation" => "prezentacja",
        _ => "podsumowanie",
    }
}

/// Class profile (Phase 16, the pilot teacher) for prompts: what the profile means for the subject.
pub fn class_profile(code: &str) -> &str {
    match code {
        "ogolny" => "ogólny",
        "humanistyczny" => "humanistyczny",
        "matematyczno_fizyczny" => "matematyczno-fizyczny",
        "medyczny" => "medyczny (biologiczno-chemiczny)",
        "spoleczny" => "społeczny (prawo, historia, wiedza o społeczeństwie)",
        "jezykowy" => "językowy",
        "informatyczny" => "informatyczny",
        "artystyczny" => "artystyczny",
        "sportowy" => "sportowy",
        other => other,
    }
}

// Phase 20 (the pilot teacher's test, 2026-11-18): the studio sent raw codes ("computers", "interactive_board",
// "flipped") into the prompts, and the model copied them into the scenario ("środki dydaktyczne:
// computers, interactive_board"). Polish labels as the teacher sees them in the app; unknown codes
// pass through unchanged.

/// Classroom equipment (class profile).
pub fn equipment(code: &str) -> &str {
    match code {
        "projector" => "projektor",
        "computers" => "komputery dla uczniów",
        "internet" => "internet",
        "interactive_board" => "tablica interaktywna",
        "phones_allowed" => "telefony uczniów (dozwolone na lekcji)",
        other => other,
    }
}

/// Lesson form - the label. Phase 24 A: the forms are methods now ([`teaching_method`]); this
/// labels the form a proposal names (the model's choice, or an older code).
pub fn lesson_form(code: &str) -> &str {
    match code {
        "new_knowledge" => "nowa wiedza",
        "problem" => "lekcja problemowa",
        "project" => "projekt",
        "flipped" => "odwrócona klasa",
        "debate" => "debata",
        "experiment" => "eksperyment",
        "text_analysis" => "analiza tekstu",
        "game" => "gra symulacyjna",
        "mixed" => "łączenie metod",
        other => other,
    }
}

/// How knowledge is checked ("Sprawdzenie wiedzy").
pub fn check_type(code: &str) -> &str {
    match code {
        "none" => "bez sprawdzania wiedzy",
        "questions" => "pytania sprawdzające na koniec lekcji",
        "kartkowka" => "kartkówka",
        "sprawdzian" => "sprawdzian",
        other => other,
    }
}

/// Exercise types ("Rodzaje ćwiczeń") - what pupils produce (Phase 24 A: workshops, debates
/// and simulation games are methods).
pub fn exercise(code: &str) -> &str {
    match code {
        "exercises" => "zadania",
        "roleplay" => "scenka",
        "essay" => "rozprawka",
        // Not the pack's presentation (the teacher's slides) - the pupils make this one.
        "presentation" => "prezentacja przygotowana przez uczniów",
        other => other,
    }
}

/// Text with equipment codes replaced by their labels, whole words only - for lessons made before
/// Phase 20, whose scenarios say "computers, interactive_board". Other words stay as they are.
pub fn plain_equipment(text: &str) -> String {
    const CODES: [&str; 4] = [
        "interactive_board",
        "phones_allowed",
        "projector",
        "computers",
    ];
    let word = |c: char| c.is_alphanumeric() || c == '_';
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while !rest.is_empty() {
        // The next run of word characters (or of other characters) as one piece.
        let first = rest.chars().next().unwrap_or(' ');
        let end = rest
            .char_indices()
            .find(|(_, c)| word(*c) != word(first))
            .map_or(rest.len(), |(i, _)| i);
        let (piece, tail) = rest.split_at(end);
        match CODES.iter().find(|c| **c == piece) {
            Some(code) => out.push_str(equipment(code)),
            None => out.push_str(piece),
        }
        rest = tail;
    }
    out
}

/// Age and exam stage of the pupils, from the school type and the year - for the studio prompts.
/// Phase 20 (the pilot teacher: the worksheet was too easy for class 4, i.e. 18-19-year-olds): the prompt said
/// only "klasa 4", which a model may read as a young class. Ages are typical, not exact.
pub fn pupils_stage(school_type: &str, grade: u8, graduating: bool) -> String {
    let g = u32::from(grade);
    let (age, exam) = match school_type {
        "sp" => (
            format!("ok. {}-{} lat", g + 6, g + 7),
            (g == 8).then_some("egzamin ósmoklasisty"),
        ),
        // Phase 25 B7: the stay at school may be prolonged.
        crate::special::SCHOOL_TYPE => (format!("ok. {}-{} lat lub starsi", g + 6, g + 7), None),
        "lo" => (
            format!("ok. {}-{} lat", g + 14, g + 15),
            (graduating || g >= 4).then_some("matura"),
        ),
        "technikum" => (
            format!("ok. {}-{} lat", g + 14, g + 15),
            Some(if graduating || g >= 5 {
                "matura i egzamin zawodowy"
            } else {
                "egzamin zawodowy"
            }),
        ),
        "bs1" | "bs2" => (
            format!("ok. {}-{} lat", g + 14, g + 15),
            Some("egzamin zawodowy"),
        ),
        "sp_dor" | "lo_dor" | "policealna" | "kkz" => ("dorośli".to_string(), None),
        _ => return String::new(),
    };
    let upper = !matches!(school_type, "sp" | "sp_dor" | crate::special::SCHOOL_TYPE);
    let mut s = format!("Uczniowie: {age}");
    if let Some(e) = exam {
        s.push_str(&format!(", przed nimi {e}"));
    }
    s.push_str(".\n");
    if upper {
        s.push_str(
            "Poziom: szkoła ponadpodstawowa - zadania wymagają analizy, interpretacji, argumentacji i zastosowania \
wiedzy w nowej sytuacji, nie tylko odtwarzania; trudność dobierz do wieku uczniów.\n",
        );
    }
    if school_type == crate::special::SCHOOL_TYPE {
        // Phase 25 B7 (2026-12-12): what 2026/378 Zał. 3 says of the teaching - practical action,
        // "wielozmysłowe poznawanie otaczającego świata", three levels of support, AAC.
        s.push_str(
            "Poziom: uczniowie z niepełnosprawnością intelektualną w stopniu umiarkowanym lub znacznym - podstawą \
jest praktyczne działanie i poznawanie wieloma zmysłami, na tematach z codziennego życia. Prosty język, krótkie \
polecenia po jednym naraz, obrazki; przewidź różne poziomy wsparcia i komunikację wspomagającą (AAC).\n",
        );
    }
    s
}

/// Difficulty chosen in "Dostosuj" (Phase 20) for the prompts; empty for `auto`. Phase 21
/// (2026-12-10, the pilot teacher's three levels): `basic` | `standard` | `advanced`, with his descriptions;
/// the Phase 20 codes `easier` / `harder` (in older designs) read as `basic` / `advanced`.
pub fn difficulty(code: &str) -> &str {
    match code {
        "basic" | "easier" => {
            "podstawowy - wprowadzenie, podstawy wiedzy i słownictwo; więcej wsparcia i przykładów"
        }
        "standard" => "standardowy - teoria i jej zastosowanie, typowo dla wieku i etapu tej klasy",
        "advanced" | "harder" => {
            "zaawansowany - zadania problemowe i praktyczne, otwarte, z mniejszą liczbą podpowiedzi (wyższy niż typowy dla tej klasy)"
        }
        _ => "",
    }
}

/// Phase 21 (2026-12-10, the pilot teacher: "Metoda dydaktyczna ... zamknięty wybór ... ale też możliwość
/// dodania metody, bo nie możemy zamykać takiego katalogu"): the method's name and what it means
/// for the lesson. Any other text is the teacher's own method, used as written.
pub fn teaching_method(code: &str) -> (&str, &str) {
    match code {
        "theory_example_practice" => (
            "teoria → przykład → praktyka",
            "krótko wprowadzasz teorię, pokazujesz ją na konkretnym przykładzie, a potem uczniowie sami stosują ją w ćwiczeniach",
        ),
        "problem" => (
            "lekcja problemowa",
            "uczniowie rozwiązują problem, a nowa wiedza wyłania się z rozwiązywania",
        ),
        "project" => (
            "praca projektowa",
            "uczniowie w zespołach przygotowują wspólny wytwór (np. plan, kampanię, prezentację) i go prezentują",
        ),
        "case_study" => (
            "studium przypadku",
            "uczniowie analizują prawdziwy lub realistyczny przypadek, szukają przyczyn i rozwiązań, a wnioski uogólniają",
        ),
        "discussion_teamwork" => (
            "dyskusja i praca zespołowa",
            "uczniowie pracują w grupach i wymieniają argumenty w uporządkowanej dyskusji; nauczyciel moderuje i podsumowuje",
        ),
        "debate" => (
            "debata (np. oksfordzka)",
            "uczniowie przygotowują i bronią stanowisk w uporządkowanej debacie (np. w formule debaty oksfordzkiej), a na końcu oceniają argumenty",
        ),
        "workshop" => (
            "warsztaty praktyczne",
            "uczniowie przez większą część lekcji wykonują praktyczne zadanie, a nauczyciel wspiera i omawia efekty",
        ),
        // Phase 20 (the pilot teacher chose "odwrócona klasa" and got an ordinary lesson: the model saw only
        // the code "flipped") - the meaning spelled out.
        "flipped" => (
            "odwrócona klasa",
            "uczniowie poznają nowy materiał PRZED lekcją (krótki tekst, film lub prezentacja do przejrzenia w domu - \
podaj go w przebiegu jako zadanie przed lekcją), a na lekcji nie ma wykładu: na początku krótko sprawdzasz, co \
zapamiętali, potem uczniowie stosują wiedzę w ćwiczeniach, dyskusji lub zadaniach w grupach",
        ),
        "experiment" => (
            "eksperyment",
            "uczniowie przeprowadzają doświadczenie, obserwują i wyciągają wnioski",
        ),
        "text_analysis" => (
            "analiza tekstu",
            "uczniowie pracują na tekście źródłowym: czytanie, analiza, interpretacja",
        ),
        "game" => (
            "gra symulacyjna",
            "uczniowie odgrywają role w symulowanej sytuacji i omawiają jej przebieg",
        ),
        "mixed" => (
            "łączenie metod",
            "łączysz kilka metod dobranych do celu lekcji",
        ),
        other => (other, ""),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Phase 25 B7: not a class of the ordinary school, nor of an upper one.
    #[test]
    fn test_the_special_primary_school_has_its_own_level() {
        let s = pupils_stage("spec_sp", 8, true);
        assert!(
            s.starts_with("Uczniowie: ok. 14-15 lat lub starsi.\n"),
            "{s}"
        );
        assert!(
            s.contains("praktyczne działanie") && s.contains("(AAC)"),
            "{s}"
        );
        assert!(
            !s.contains("egzamin") && !s.contains("ponadpodstawowa"),
            "{s}"
        );
        assert!(!pupils_stage("sp", 8, true).contains("AAC"));
    }

    #[test]
    fn test_equipment_codes_become_labels_whole_words_only() {
        assert_eq!(
            plain_equipment("computers, interactive_board"),
            "komputery dla uczniów, tablica interaktywna"
        );
        assert_eq!(
            plain_equipment("projektor i computers (2 szt.)"),
            "projektor i komputery dla uczniów (2 szt.)"
        );
        assert_eq!(plain_equipment("minicomputers_lab"), "minicomputers_lab");
        assert_eq!(lesson_form("flipped"), "odwrócona klasa");
        assert_eq!(lesson_form("odwrócona klasa"), "odwrócona klasa");
    }

    #[test]
    fn test_difficulty_levels_and_old_codes() {
        assert!(difficulty("basic").starts_with("podstawowy"));
        assert_eq!(difficulty("easier"), difficulty("basic"));
        assert_eq!(difficulty("harder"), difficulty("advanced"));
        assert!(difficulty("standard").contains("teoria i jej zastosowanie"));
        assert_eq!(difficulty("auto"), "");
    }

    #[test]
    fn test_teaching_methods_and_own_method() {
        assert_eq!(teaching_method("case_study").0, "studium przypadku");
        // Phase 24 A: the former lesson forms are methods with their meaning.
        assert!(teaching_method("flipped").1.contains("PRZED lekcją"));
        // The list itself lives in domain::studio::taxonomy (pipeline tests check every one).
        for m in [
            "problem",
            "debate",
            "experiment",
            "text_analysis",
            "game",
            "mixed",
        ] {
            assert!(!teaching_method(m).1.is_empty(), "{m}");
        }
        assert_eq!(teaching_method("metoda stacji"), ("metoda stacji", ""));
    }

    #[test]
    fn test_class_subject_prefers_the_teachers_name() {
        assert_eq!(class_subject("polski", None), "język polski");
        assert_eq!(class_subject("polski", Some("  ")), "język polski");
        assert_eq!(
            class_subject("marketing_reklama", Some("Kampanie reklamowe")),
            "Kampanie reklamowe"
        );
    }

    /// Phase 25 (2026-12-11): every subject of the catalog has its Polish name - a code without
    /// one would reach documents and prompts as "przedmiot ogólny".
    #[test]
    fn test_every_subject_has_its_polish_name() {
        for code in crate::SUBJECTS.iter().filter(|c| **c != "inny") {
            assert_ne!(subject(code), "przedmiot ogólny", "{code}");
        }
    }
}
