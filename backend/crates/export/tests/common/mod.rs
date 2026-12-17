//! Shared sample programme for the export tests (fonts from the Debian package).
#![allow(dead_code)]

use chrono::{NaiveDate, TimeZone, Utc};
use domain::generation::{Milestone, Outline, Unit};
use export::{ExportClass, ExportData, ExportLesson};
use std::io::Read;

pub const FONT_DIR: &str = "/usr/share/fonts/truetype/dejavu";

pub fn sample() -> ExportData {
    let unit = |index: u32, title: &str, from: u32, to: u32| Unit {
        index,
        title: title.into(),
        lessons: to - from + 1,
        goals: vec![],
        milestone: (index == 2).then(|| Milestone {
            kind: "test".into(),
            title: "Sprawdzian".into(),
        }),
        from_seq: from,
        to_seq: to,
        from_period: 1,
        to_period: 2,
    };
    let lessons = (1..=6)
        .map(|seq| ExportLesson {
            seq,
            period_index: (seq - 1) / 4 + 1,
            date: NaiveDate::from_ymd_opt(2026, 9, seq),
            unit_index: if seq <= 3 { 1 } else { 2 },
            topic: format!("Źródła reklamy - żółć i gęś {seq}"),
            objectives: vec!["Uczeń wyjaśnia pojęcie".into()],
            activities: "Rozmowa, ćwiczenie".into(),
            homework: (seq % 2 == 0).then(|| "Zadanie".to_string()),
            reading: (seq == 1).then(|| "pan_tadeusz".to_string()),
            reading_text: None,
            edited: false,
            requirements: vec!["I.1.1 Rozpoznaje konwencję epoki".into()],
            culture_refs: (seq == 2)
                .then(|| "Bohater w popkulturze: Batman".to_string())
                .into_iter()
                .collect(),
            cont: false,
        })
        .collect();
    ExportData {
        school_name: "Technikum Demo nr 1".into(),
        school_year: "2026/2027".into(),
        licence_id: "lic-123".into(),
        teacher_name: "Anna Nowak".into(),
        class: ExportClass {
            school: None,
            name: "4TR".into(),
            subject: "marketing_reklama".into(),
            subject_name: None,
            school_type: "technikum".into(),
            study_form: "dzienna".into(),
            grade: 4,
            qualification: Some("pgf08".into()),
        },
        period_kind: "week".into(),
        outline: Outline {
            summary: "Plan".into(),
            units: vec![unit(1, "Wstęp", 1, 3), unit(2, "Kampanie", 4, 6)],
        },
        lessons,
        materials: vec![(2, materials())],
        generated_at: Utc.with_ymd_and_hms(2026, 10, 9, 12, 0, 0).unwrap(),
        plan_tracking: true,
        hours_per_week: Some(3),
    }
}

pub fn materials() -> domain::materials::UnitMaterials {
    use domain::materials::*;
    let qa = |q: &str| Qa {
        question: q.into(),
        answer: format!("odp. {q}"),
    };
    UnitMaterials {
        summary: "Podsumowanie działu o kampaniach".into(),
        key_terms: vec![Term {
            term: "Kampania".into(),
            definition: "Zaplanowane działania".into(),
        }],
        exercises: vec![qa("Co to jest kampania?")],
        requirements: Requirements {
            konieczne: vec!["Zna pojęcie kampanii".into()],
            ..Default::default()
        },
        support: Support {
            explanation: "Proste wyjaśnienie".into(),
            worked_example: "Przykład".into(),
            diagnostic: vec![qa("Pytanie diagnostyczne")],
            exercises: vec![SupportExercise {
                question: "Zadanie łatwe".into(),
                hint: "Wskazówka".into(),
                answer: "Rozwiązanie łatwe".into(),
                level: 1,
            }],
            catch_up: "Plan nadrobienia".into(),
        },
    }
}

pub fn docx_text(bytes: &[u8], part: &str) -> String {
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut s = String::new();
    zip.by_name(part).unwrap().read_to_string(&mut s).unwrap();
    s
}
