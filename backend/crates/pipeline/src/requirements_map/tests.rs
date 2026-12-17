use super::*;

fn off(code: &str) -> OfficialRequirement {
    OfficialRequirement {
        code: code.into(),
        text: format!("tekst {code}"),
        optional: None,
    }
}

#[test]
fn test_stages_follow_the_unit_and_the_test_checks_it_all() {
    let topics: Vec<String> = ["Czym są dane?", "Źródła danych", "Ćwiczenia", "Zaliczenie"]
        .map(String::from)
        .to_vec();
    let codes = vec![
        vec!["PGF.08.4.1".to_string()],
        vec!["PGF.08.5.1".to_string(), "PGF.08.4.1".to_string()],
        vec!["PGF.08.5.1".to_string()],
        vec![],
    ];
    let official = vec![off("PGF.08.4.1"), off("PGF.08.5.1")];
    let t = tags(&topics, &codes, &official);
    let st = |i: usize| {
        t[i].iter()
            .map(|r| (r.code.clone().unwrap(), r.stage.clone()))
            .collect::<Vec<_>>()
    };
    assert_eq!(st(0), [("PGF.08.4.1".into(), "introduce".into())]);
    assert_eq!(
        st(1),
        [
            ("PGF.08.5.1".into(), "introduce".into()),
            ("PGF.08.4.1".into(), "practice".into())
        ]
    );
    assert_eq!(st(2), [("PGF.08.5.1".into(), "practice".into())]);
    assert_eq!(
        st(3),
        [
            ("PGF.08.4.1".into(), "check".into()),
            ("PGF.08.5.1".into(), "check".into())
        ]
    );
    assert_eq!(t[0][0].text, "tekst PGF.08.4.1");
    assert!(t.iter().all(|l| domain::plan::valid_requirements(l)));
}

#[test]
fn test_the_model_chooses_requirement_texts_and_each_maps_back_to_its_code() {
    let mut list = vec![off("PGF.08.4.1"), off("PGF.08.5.1")];
    // The same text twice (it happens across qualifications): each gets its code.
    list.push(OfficialRequirement {
        code: "PGF.07.1.1".into(),
        text: "tekst PGF.08.4.1".into(),
        optional: None,
    });
    let c = choices(&list);
    assert_eq!(
        c[1],
        ("tekst PGF.08.5.1".to_string(), "PGF.08.5.1".to_string())
    );
    assert_eq!(c[0].0, "tekst PGF.08.4.1 (PGF.08.4.1)");
    assert_eq!(c[2].0, "tekst PGF.08.4.1 (PGF.07.1.1)");
    let texts: Vec<String> = c.iter().map(|(t, _)| t.clone()).collect();
    let s = schema(&texts);
    let keys: Vec<&String> = s["properties"].as_object().unwrap().keys().collect();
    assert_eq!(keys, ["reason", "requirements"], "the reason comes first");
    assert_eq!(
        s["properties"]["requirements"]["items"]["enum"][1],
        "tekst PGF.08.5.1"
    );
    let g = llm::schema_gbnf::grammar(&s).unwrap();
    assert!(g.contains(r#""\"tekst PGF.08.5.1\"""#), "{g}");
    assert!(g.contains("char{0,160}"), "the reason is held short: {g}");
}

#[test]
fn test_the_official_lists_give_unique_choices() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../data/podstawa/technik-reklamy-333907.json"
    );
    let v: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let list: Vec<OfficialRequirement> = serde_json::from_value(v["requirements"].clone()).unwrap();
    for prefix in ["PGF.07.", "PGF.08."] {
        let mine: Vec<OfficialRequirement> = list
            .iter()
            .filter(|r| r.code.starts_with(prefix))
            .cloned()
            .collect();
        let c = choices(&mine);
        let mut texts: Vec<&String> = c.iter().map(|(t, _)| t).collect();
        texts.sort();
        texts.dedup();
        assert_eq!(texts.len(), mine.len(), "{prefix}");
        assert!(mine.len() > 20, "{prefix}");
    }
}

#[tokio::test]
async fn test_mock_map_gives_every_lesson_a_known_code() {
    let mut c = crate::outline::tests::ctx(12);
    c.podstawa = vec![off("PGF.08.4.1"), off("PGF.08.5.1")];
    let unit = Unit {
        index: 1,
        title: "Dane".into(),
        lessons: 3,
        goals: vec![],
        milestone: None,
        from_seq: 1,
        to_seq: 3,
        from_period: 1,
        to_period: 1,
    };
    let lessons: Vec<LessonDraft> = (1..=3)
        .map(|i| LessonDraft {
            topic: format!("T{i}"),
            objectives: vec![],
            activities: String::new(),
            homework: None,
            reading: None,
            requirements: vec![],
            culture_refs: vec![],
            continues: false,
        })
        .collect();
    let (codes, _) = run_map(&Provider::Mock, &c, &unit, &lessons).await.unwrap();
    // The mock picks the choices in turn; each text maps back to its code.
    assert_eq!(
        codes,
        [
            vec!["PGF.08.4.1".to_string()],
            vec!["PGF.08.5.1".to_string()],
            vec!["PGF.08.4.1".to_string()]
        ]
    );
    let list: Vec<String> = choices(&c.podstawa).into_iter().map(|(t, _)| t).collect();
    let u = user(&c, &unit, &lessons, 1, &areas::block(&[], &[0, 1], &list));
    assert!(u.contains("- tekst PGF.08.5.1\n"), "{u}");
    assert!(
        u.ends_with("Lekcja 2: T2 - cele: "),
        "the lesson comes last (cached prefix): {u}"
    );
    assert!(u.contains("1. T1\n2. T2\n3. T3"));
}

#[test]
fn test_the_unit_shortlist_takes_the_strong_levels_else_the_weak_ones() {
    // Levels: 0 tak, 1 częściowo, 2 słabo, 3 nie.
    assert_eq!(judge::shortlist(&[3, 1, 2, 0, 3]), [1, 3]);
    assert_eq!(judge::shortlist(&[3, 2, 3, 2]), [1, 3]);
    assert!(judge::shortlist(&[3, 3]).is_empty());
    let s = judge::schema();
    assert_eq!(s["properties"]["ocena"]["enum"][2], "słabo");
    assert!(llm::schema_gbnf::grammar(&s).unwrap().contains("częściowo"));
}

#[test]
fn test_the_judge_prompt_ends_with_the_requirement_and_lesson_choices_may_be_empty() {
    let c = crate::outline::tests::ctx(12);
    let unit = Unit {
        index: 3,
        title: "Badania".into(),
        lessons: 1,
        goals: vec![],
        milestone: None,
        from_seq: 1,
        to_seq: 1,
        from_period: 1,
        to_period: 1,
    };
    let lesson = LessonDraft {
        topic: "Ankietyzacja".into(),
        objectives: vec!["Uczeń projektuje ankietę".into()],
        activities: String::new(),
        homework: None,
        reading: None,
        requirements: vec![],
        culture_refs: vec![],
        continues: false,
    };
    let u = judge::user(
        &c,
        &unit,
        std::slice::from_ref(&lesson),
        "planuje badania",
        None,
    );
    assert!(u.contains("1. Ankietyzacja - cele: Uczeń projektuje ankietę"));
    assert!(u.ends_with("Wymaganie: planuje badania"), "{u}");
    let s = schema(&["a".to_string()]);
    assert!(s["properties"]["requirements"].get("minItems").is_none());
}

/// Phase 25 step 10 (2026-12-12): a long list's areas are asked first, with the same start as a
/// requirement's question (one prompt cache), and the map still gives every lesson known codes.
#[tokio::test]
async fn test_a_long_list_asks_its_areas_first() {
    let mut c = crate::outline::tests::ctx(12);
    c.podstawa = (1..=100)
        .map(|i| off(&format!("1.1.{i}")))
        .chain((1..=60).map(|i| off(&format!("5.1.{i}"))))
        .collect();
    c.podstawa_sections = [
        ("1", "Edukacja językowa – polonistyczna"),
        ("1.1", "czytanie"),
        ("5", "Edukacja matematyczna"),
        ("5.1", "liczby"),
    ]
    .map(|(k, t)| domain::plan::curriculum::Section {
        code: k.into(),
        title: t.into(),
    })
    .to_vec();
    let unit = Unit {
        index: 1,
        title: "Jesień".into(),
        lessons: 1,
        goals: vec![],
        milestone: None,
        from_seq: 1,
        to_seq: 1,
        from_period: 1,
        to_period: 1,
    };
    let lesson = LessonDraft {
        topic: "Liczymy liście".into(),
        objectives: vec!["dodaje w zakresie 10".into()],
        activities: String::new(),
        homework: None,
        reading: None,
        requirements: vec![],
        culture_refs: vec![],
        continues: false,
    };
    let lessons = std::slice::from_ref(&lesson);
    let a = areas::areas(&c);
    assert_eq!(a.len(), 2);
    let q = judge::area_user(&c, &unit, lessons, &a[1]);
    assert!(
        q.ends_with("Obszar: Edukacja matematyczna (w tym: liczby)"),
        "{q}"
    );
    let r = judge::user(&c, &unit, lessons, "dodaje liczby", Some(&a[1].title));
    assert!(
        r.ends_with("Wymaganie (obszar: Edukacja matematyczna): dodaje liczby"),
        "{r}"
    );
    let common = q.chars().zip(r.chars()).take_while(|(x, y)| x == y).count();
    assert!(
        r[..r.char_indices().nth(common).unwrap().0].ends_with(
            "- lekcje:\n1. Liczymy liście - cele: dodaje w zakresie 10\n\nZadanie: dostaniesz jed"
        ),
        "the class and the lessons come first in both: {r}"
    );
    let (codes, _) = run_map(&Provider::Mock, &c, &unit, lessons).await.unwrap();
    assert_eq!(codes, [vec!["1.1.1".to_string()]]);
}

/// Phase 25 B5 (2026-12-12): a local model's shortlist keeps the judge's best answers - "tak"
/// before "częściowo" - and within a level goes round the headings, so one long area does not
/// fill it (the rehearsal: area 1 took 38 of 40, the maths lesson got nothing); a stronger area
/// wins a round's ties. Given back in the document's order; a cloud model (no cap) keeps it all.
#[test]
fn test_a_local_model_s_shortlist_keeps_the_best_answers_of_every_heading() {
    use judge::{LOCAL_SHORTLIST, capped, shortlist};
    // 120 kept: headings 1 (0-59), 5 (60-79), 6 (80-99), 10 (100-119); all "częściowo" but 70
    // and 90 ("tak"); heading 10's area was answered "częściowo".
    let level: Vec<usize> = (0..120).map(|i| usize::from(i != 70 && i != 90)).collect();
    let head = |i: usize| match i {
        0..60 => "1",
        60..80 => "5",
        80..100 => "6",
        _ => "10",
    };
    let heads: Vec<&str> = (0..120).map(head).collect();
    let by_area: Vec<usize> = (0..120).map(|i| usize::from(i >= 100)).collect();
    let keep = shortlist(&level);
    assert_eq!(keep.len(), 120);
    assert_eq!(capped(keep.clone(), &level, &by_area, &heads, None), keep);
    let local = capped(keep, &level, &by_area, &heads, Some(LOCAL_SHORTLIST));
    assert_eq!(local.len(), LOCAL_SHORTLIST);
    assert!(local.windows(2).all(|w| w[0] < w[1]), "document order");
    assert!(
        local.contains(&70) && local.contains(&90),
        "the \"tak\" first"
    );
    // 38 "częściowo" round four headings: 9 rounds of each, then the stronger areas' 10th.
    let per = |h: &str| {
        local
            .iter()
            .filter(|i| heads[**i] == h && level[**i] == 1)
            .count()
    };
    assert_eq!((per("1"), per("5"), per("6"), per("10")), (10, 10, 9, 9));
    assert_eq!(&local[..3], &[0, 1, 2], "each heading from its top");
    assert_eq!(judge::heading("8.4.a"), "8.4");
    assert_eq!(judge::heading("ZR I.1.3"), "ZR I.1");
    assert_eq!(judge::heading("D"), "D");
    // A shortlist within the cap is kept whole.
    let few = vec![2, 5, 9];
    assert_eq!(
        capped(few.clone(), &level, &by_area, &heads, Some(LOCAL_SHORTLIST)),
        few
    );
}

/// Phase 25 B5: only a keyless OpenAI-compatible server is a local model.
#[test]
fn test_only_a_keyless_model_server_is_local() {
    let config = |kind: &str, key: &str| llm::ProviderConfig {
        kind: kind.into(),
        base_url: "http://192.168.1.10:8080".into(),
        api_key: key.into(),
        models: ["m".into(), "m".into(), "m".into()],
        timeout_secs: 60,
        json_mode: llm::JsonMode::Schema,
    };
    let p = |kind: &str, key: &str| Provider::from_config(&config(kind, key)).unwrap();
    assert!(p("openai", "").is_local());
    assert!(!p("openai", "test-key").is_local());
    assert!(!p("anthropic", "test-key").is_local());
    assert!(!Provider::Mock.is_local());
}
