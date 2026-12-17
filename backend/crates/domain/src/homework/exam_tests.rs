use super::*;

const EXAM: &str = "Sprawdzian - Romantyzm
Odpowiadaj pełnymi zdaniami.
Czas: 45 minut.

Zadanie 1. (1 pkt)
Kto napisał „Dziady”? Wybierz jedną odpowiedź.
A. Adam Mickiewicz
B. Juliusz Słowacki
C. Zygmunt Krasiński

Zadanie 2. Podkreśl poprawne dokończenie zdania. [0-2 p.]
Ballada to utwór
a) epicki
b) liryczno-epicki
c) dramatyczny

3. W którym roku ukazały się „Ballady i romanse”? (1 pkt)

4) Wyjaśnij, czym jest romantyczny bunt. Uwzględnij:
1. postawę bohatera,
2. jego stosunek do Boga.
a) w „Dziadach”
b) w „Kordianie”
(3 pkt)

Klucz odpowiedzi
1. A
2. b) liryczno-epicki
3. 1822
4. Bohater sprzeciwia się porządkowi świata;
   odpowiedź musi mieć dwa przykłady.
";

#[test]
fn test_an_exam_with_a_key_becomes_tasks() {
    let b = parse(EXAM);
    assert_eq!(b.title, "Sprawdzian - Romantyzm");
    assert_eq!(b.intro, "Odpowiadaj pełnymi zdaniami.\nCzas: 45 minut.");
    let t = &b.variants[0].tasks;
    assert_eq!(t.len(), 4, "{t:#?}");
    assert_eq!(
        t.iter().map(|t| t.kind.as_str()).collect::<Vec<_>>(),
        ["choice", "choice", "calc", "open"]
    );
    assert_eq!(t.iter().map(|t| t.points).collect::<Vec<_>>(), [1, 2, 1, 3]);
    assert_eq!(
        t[0].options,
        ["Adam Mickiewicz", "Juliusz Słowacki", "Zygmunt Krasiński"]
    );
    assert_eq!(t[0].text, "Kto napisał „Dziady”? Wybierz jedną odpowiedź.");
    assert_eq!(
        t[1].text,
        "Podkreśl poprawne dokończenie zdania.\nBallada to utwór"
    );
    assert_eq!(t[1].options.len(), 3);
    assert_eq!(t[2].text, "W którym roku ukazały się „Ballady i romanse”?");
    // Not a choice: the numbered list and the lettered lines stay in the task, in order.
    assert!(t[3].options.is_empty());
    assert_eq!(
        t[3].text,
        "Wyjaśnij, czym jest romantyczny bunt. Uwzględnij:\n1. postawę bohatera,\n2. jego stosunek do Boga.\na) w „Dziadach”\nb) w „Kordianie”"
    );
    let k = &b.key[0].items;
    assert_eq!(
        k.iter().map(|k| k.correct).collect::<Vec<_>>(),
        [Some(0), Some(1), None, None]
    );
    assert_eq!(k[2].answer, "1822");
    assert_eq!(
        k[3].answer,
        "Bohater sprzeciwia się porządkowi świata;\nodpowiedź musi mieć dwa przykłady."
    );
    assert!(crate::homework::task::validate(&b).is_ok());
}

#[test]
fn test_a_compact_key_and_an_exam_without_one() {
    let b = parse(
        "Kartkówka\nZad. 1 Wybierz: A) tak\nA) tak\nB) nie\nZad. 2\nA. jeden\nB. dwa\nOdpowiedzi:\n1B 2A\n",
    );
    let t = &b.variants[0].tasks;
    assert_eq!(t.len(), 2);
    assert_eq!(
        (t[0].text.as_str(), t[0].options.clone()),
        (
            "Wybierz: A) tak",
            vec!["tak".to_string(), "nie".to_string()]
        )
    );
    assert_eq!(
        b.key[0]
            .items
            .iter()
            .map(|k| k.answer.as_str())
            .collect::<Vec<_>>(),
        ["B", "A"]
    );
    assert_eq!(b.key[0].items[1].correct, Some(0));

    let b = parse(
        "Zadanie 1. Opisz bohatera.\nZadanie 2. A. Mickiewicz napisał „Pana Tadeusza”. Oceń.\n",
    );
    let t = &b.variants[0].tasks;
    assert_eq!((b.title.as_str(), t.len()), ("", 2));
    assert_eq!(t[1].kind, "open", "a single \"A.\" is not a choice");
    assert_eq!(t[1].text, "A. Mickiewicz napisał „Pana Tadeusza”. Oceń.");
    assert!(
        b.key[0]
            .items
            .iter()
            .all(|k| k.answer.is_empty() && k.correct.is_none())
    );
    assert!(
        parse("Bez zadań\n\nTylko tekst.").variants[0]
            .tasks
            .is_empty()
    );
}
