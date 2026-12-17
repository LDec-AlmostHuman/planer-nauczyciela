//! Prompts of Phase 09: links between materials (`refs`), regenerating one item, reviewing the
//! whole pack before it is shared.

use domain::studio::RelatedMaterial;
use domain::studio::items::{items, make_ref, text};

/// Characters of each item quoted to the next material, and after an answer that broke off.
pub const RELATED_CHARS: usize = 220;
pub const RELATED_SHORT: usize = 70;

/// Materials already in the pack, as addressable items the new material may refer to.
pub fn related(materials: &[RelatedMaterial], chars: usize) -> String {
    if materials.is_empty() {
        return String::new();
    }
    let mut s = String::from(
        "\nMateriały już przygotowane w tym pakiecie - zachowaj te same dane, liczby, nazwy i przykłady. \
W polu refs kroków scenariusza i slajdów podaj identyfikatory elementów, których dany krok lub slajd używa \
(tylko z tej listy):\n",
    );
    for m in materials {
        for (path, item) in items(&m.kind, &m.content) {
            let t: String = text(item)
                .replace('\n', " / ")
                .chars()
                .take(chars)
                .collect();
            s.push_str(&format!("- {}: {t}\n", make_ref(&m.kind, &path)));
        }
    }
    s
}

/// Instruction for regenerating one item.
/// Phase 27: with `split` the item is made into two, each with a part of its content.
pub fn item(kind: &str, path: &str, instruction: &str, split: bool, material_json: &str) -> String {
    let what = if instruction.trim().is_empty() {
        "Przygotuj lepszą wersję tego elementu, zgodną z celem lekcji i pozostałymi elementami."
            .to_string()
    } else {
        format!(
            "Zmień element zgodnie z poleceniem:\n\"\"\"\n{}\n\"\"\"",
            instruction.trim()
        )
    };
    if split {
        return format!(
            "Materiał ({kind}) w całości (JSON):\n{material_json}\n\nPodziel element {path} na DWA kolejne elementy. {what}\n\
Rozdziel między nie całą obecną treść (nic nie pomijaj, niczego nie powtarzaj): pierwszy zostaje na swoim miejscu (item), \
drugi stoi zaraz za nim (second). Każdy ma własny tytuł i najwyżej 4 krótkie punkty; przykład i notatki trafiają tam, \
gdzie pasują. Pozostałe elementy zostają bez zmian. Zwróć obiekt {{\"item\": ..., \"second\": ...}}."
        );
    }
    format!(
        "Materiał ({kind}) w całości (JSON):\n{material_json}\n\nPrzygotuj od nowa TYLKO element {path}. {what}\n\
Pozostałe elementy zostają bez zmian - nowy element musi do nich pasować (numeracja, dane, odpowiedzi, odwołania). \
Zwróć obiekt {{\"item\": ...}} o kształcie tego elementu."
    )
}

/// Instruction for the pack review.
pub const REVIEW: &str = "Sprawdź cały pakiet lekcji przed udostępnieniem uczniom. Szukaj: błędnych odpowiedzi \
w kluczu, błędów w obliczeniach, niezgodnych danych między materiałami (liczby, nazwy, przykłady), poleceń bez \
potrzebnych danych, nierealnego czasu, wymagań bez ćwiczenia lub sprawdzenia, różnicy trudności grup A i B, \
niejasnych poleceń. Każdy problem opisz krótko po polsku z propozycją poprawy; podaj kind i path elementu \
(JSON pointer), jeśli dotyczy jednego elementu. Gdy wszystko jest w porządku, zwróć pustą listę. \
Severity: error - błąd merytoryczny lub w kluczu, warning - niespójność, suggestion - usprawnienie.";
