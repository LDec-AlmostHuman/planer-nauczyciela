//! Phase 21 (plan H1, the pilot teacher's nine materials): the one list of material kinds. Everything that
//! only needs to know which kinds exist - the pack picker, validation, the default pack, the
//! generation order, the item lists, the model tier - is read from here. What differs in
//! content (shape, schema, prompt, mock, documents, checks) stays a `match` per kind, and
//! `kinds_tests.rs` fails when a kind listed here is missing from one of them - several of those
//! matches used to fall back to the quiz without a word.
//!
//! Phase 22 (the pilot teacher's prototype): who each kind is for (`pupils`), two new kinds -
//! the examples with a case study and the class-wide adapted version - and the default pack of
//! his "Pakiet lekcji" (scenario, study note, examples, worksheet, presentation, review, key,
//! adapted version; the quiz became optional).

/// One material kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Kind {
    /// Code used in the API and the database.
    pub code: &'static str,
    /// Polish name (prompts and documents).
    pub name: &'static str,
    /// In the default pack of a new lesson.
    pub default: bool,
    /// Offered for new lessons. The vademecum is kept for older lessons only - its place is
    /// the pupils' note with the "słowniczek" wzór.
    pub offered: bool,
    /// Made by the assistant. The answer key is built from the other materials instead.
    pub generated: bool,
    /// Behind the multimedia flag (Phase 12, CR-03).
    pub multimedia: bool,
    /// Generation order, lowest first: tasks and questions before the slides and the scenario
    /// steps that refer to them.
    pub rank: u8,
    /// Where the items are: (list, inner list) - inner empty for a flat list, both empty when
    /// the material has no items of its own.
    pub items: (&'static str, &'static str),
    /// Made by the stronger model tier (answers, points and formulas must be right).
    pub careful: bool,
    /// Phase 22: handed to the pupils (their page and download); `false` for what only the
    /// teacher uses - the scenario, the answer key and the quiz and test before they are written.
    pub pupils: bool,
}

const fn kind(code: &'static str, name: &'static str) -> Kind {
    Kind {
        code,
        name,
        default: false,
        offered: true,
        generated: true,
        multimedia: false,
        rank: 5,
        items: ("", ""),
        careful: false,
        pupils: true,
    }
}

/// Every kind, in the pilot teacher's order ("Materiały do przygotowania" 1-9) with the examples after the
/// note and the adapted version after the exit ticket (Phase 22), then the older vademecum and
/// the animation.
pub const KINDS: [Kind; 13] = [
    Kind {
        default: true,
        rank: 9,
        items: ("steps", ""),
        careful: true,
        pupils: false,
        ..kind("scenario", "scenariusz lekcji")
    },
    Kind {
        default: true,
        rank: 7,
        items: ("slides", ""),
        ..kind("presentation", "prezentacja")
    },
    Kind {
        default: true,
        rank: 1,
        items: ("tasks", ""),
        ..kind("worksheet", "karta pracy ucznia")
    },
    Kind {
        default: true,
        generated: false,
        rank: 0,
        pupils: false,
        ..kind("answer_key", "klucz odpowiedzi")
    },
    Kind {
        default: true,
        rank: 4,
        items: ("sections", ""),
        ..kind("note", "notatka do nauki")
    },
    // Phase 22 (the pilot teacher's "Przykłady"): worked examples and a case study with data; the case
    // study's answers go to the answer key.
    Kind {
        default: true,
        rank: 4,
        items: ("examples", ""),
        ..kind("examples", "przykłady i studium przypadku")
    },
    Kind {
        offered: false,
        rank: 4,
        items: ("sections", "items"),
        ..kind("vademecum", "vademecum")
    },
    Kind {
        rank: 2,
        items: ("variants", "questions"),
        careful: true,
        pupils: false,
        ..kind("quiz", "kartkówka")
    },
    Kind {
        rank: 3,
        items: ("variants", "questions"),
        careful: true,
        pupils: false,
        ..kind("test", "sprawdzian")
    },
    Kind {
        rank: 3,
        careful: true,
        ..kind("spreadsheet", "arkusz kalkulacyjny")
    },
    Kind {
        default: true,
        rank: 5,
        items: ("prompts", ""),
        ..kind("exit_ticket", "bilet wyjścia i powtórka")
    },
    // Phase 22 (the pilot teacher's "wersja dostosowana"): the same goals in simpler words, for the whole
    // class - no data about any pupil. Made after the note and the worksheet it simplifies.
    Kind {
        default: true,
        rank: 6,
        items: ("tasks", ""),
        ..kind("adapted", "wersja dostosowana")
    },
    Kind {
        multimedia: true,
        rank: 8,
        items: ("scenes", ""),
        ..kind("animation", "animacja")
    },
];

#[derive(Clone, Copy)]
enum Pick {
    All,
    Default,
    Multimedia,
    Generated(u8),
}

impl Pick {
    const fn keeps(self, k: &Kind) -> bool {
        match self {
            Pick::All => true,
            Pick::Default => k.default,
            Pick::Multimedia => k.multimedia,
            Pick::Generated(rank) => k.generated && k.rank == rank,
        }
    }
}

const fn count(p: Pick) -> usize {
    let (mut n, mut i) = (0, 0);
    while i < KINDS.len() {
        if p.keeps(&KINDS[i]) {
            n += 1;
        }
        i += 1;
    }
    n
}

const fn codes<const N: usize>(p: Pick) -> [&'static str; N] {
    let mut out = [""; N];
    let (mut n, mut i) = (0, 0);
    while i < KINDS.len() {
        if p.keeps(&KINDS[i]) {
            out[n] = KINDS[i].code;
            n += 1;
        }
        i += 1;
    }
    out
}

const fn generated() -> usize {
    let (mut n, mut r) = (0, 0);
    while r < 16 {
        n += count(Pick::Generated(r));
        r += 1;
    }
    n
}

const fn by_rank<const N: usize>() -> [&'static str; N] {
    let mut out = [""; N];
    let (mut n, mut r) = (0, 0);
    while r < 16 {
        let mut i = 0;
        while i < KINDS.len() {
            if Pick::Generated(r).keeps(&KINDS[i]) {
                out[n] = KINDS[i].code;
                n += 1;
            }
            i += 1;
        }
        r += 1;
    }
    out
}

/// Every known kind, in display order.
pub const ALL_KINDS: [&str; count(Pick::All)] = codes(Pick::All);
/// The default pack of a new lesson, in display order.
pub const MATERIAL_KINDS: [&str; count(Pick::Default)] = codes(Pick::Default);
/// Kinds behind the multimedia flag (Phase 12, CR-03).
pub const OPTIONAL_KINDS: [&str; count(Pick::Multimedia)] = codes(Pick::Multimedia);
/// Kinds the assistant makes, in generation order.
pub const GENERATION_ORDER: [&str; generated()] = by_rank();

/// The kind with this code.
pub fn kind_of(code: &str) -> Option<&'static Kind> {
    KINDS.iter().find(|k| k.code == code)
}

/// A kind a lesson may contain (the multimedia ones only with the flag on). Older kinds still
/// count, so the older lessons that have them can be changed.
pub fn allowed(code: &str, multimedia: bool) -> bool {
    kind_of(code).is_some_and(|k| multimedia || !k.multimedia)
}

/// A kind the assistant makes (not built from other materials).
pub fn is_generated(code: &str) -> bool {
    kind_of(code).is_some_and(|k| k.generated)
}

/// Phase 22: a kind the pupils get (their download now, their page in the pupils' module).
pub fn for_pupils(code: &str) -> bool {
    kind_of(code).is_some_and(|k| k.pupils)
}

#[cfg(test)]
#[path = "kinds_tests.rs"]
mod tests;
