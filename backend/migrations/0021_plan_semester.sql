-- Phase 21 (the pilot teacher: "Utwórz nowy rozkład - ... Semestr, Łączna liczba godzin, Zakres materiału,
-- Dodatkowe założenia"): a plan for the whole year or one semester, and the teacher's scope and
-- assumptions it was made from (kept to fill the form again). The total hours are kept as the
-- reserve: the semester's lessons minus the hours.
ALTER TABLE programmes ADD COLUMN semester text NOT NULL DEFAULT 'year'
    CHECK (semester IN ('year', 'I', 'II'));
ALTER TABLE programmes ADD COLUMN brief jsonb NOT NULL DEFAULT '{}';
