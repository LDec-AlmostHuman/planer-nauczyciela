// Polish - Phase 10 requirement tags (lesson editor, cards) and the requirement map.
// Merged into the `plan` namespace by plan.ts.
// Non-breaking spaces after single-letter words and between numbers and units are real U+00A0.
export const planReqs = {
  reqTitle: "Wymagania z\u00a0podstawy programowej",
  reqLeadDoc:
    "Wyszukaj wymaganie w\u00a0dokumencie „{title}” albo dodaj własne.",
  reqLeadFree:
    "Dla tego przedmiotu nie wczytano podstawy programowej - wpisz wymagania własnymi słowami.",
  reqText: "Wymaganie",
  reqStage: "Co robimy na tej lekcji",
  reqAdd: "Dodaj własne wymaganie",
  reqRemove: "Usuń wymaganie",
  reqMax: "Lekcja może mieć najwyżej 6\u00a0wymagań.",
  reqSearch: "Szukaj w\u00a0podstawie (kod lub treść)",
  reqNoMatch: "Brak pasujących wymagań.",
  // Phase 25 B2 (2026-12-12): the act's own words for a requirement left to the teacher.
  reqOptional: "fakultatywne",
  reqOptionalHint:
    "Wymaganie fakultatywne: o jego realizacji decyduje nauczyciel.",
  reqChoice: "do wyboru",
  reqChoiceHint:
    "Wymaganie do wyboru: nauczyciel wybiera co najmniej jedno w\u00a0dziale.",
  reqPick: "Dodaj {code}",
  stage_introduce: "wprowadzenie",
  stage_practice: "ćwiczenie",
  stage_check: "sprawdzenie",
  // Phase 16 (the pilot teacher asked what "etap" means): plain verbs on the lesson cards.
  chip_introduce: "wprowadzamy",
  chip_practice: "ćwiczymy",
  chip_check: "sprawdzamy",
  mapTitle: "Mapa wymagań",
  mapLead:
    "Każde wymaganie z\u00a0lekcjami, w\u00a0których jest wprowadzane, ćwiczone i\u00a0sprawdzane. Kliknij numer lekcji, aby do niej przejść.",
  mapEmpty: "Lekcje nie mają jeszcze wymagań. Dodasz je w\u00a0edycji lekcji.",
  mapCount: "Wymagania: {n}, z\u00a0lukami: {gaps}",
  mapNone: "brak",
  stageDone: "zrealizowane",
  gap_introduce: "brak wprowadzenia",
  gap_practice: "brak ćwiczenia",
  gap_check: "brak sprawdzenia",
  lessonLink: "Przejdź do lekcji {n}",
  official: "podstawa programowa",
};
