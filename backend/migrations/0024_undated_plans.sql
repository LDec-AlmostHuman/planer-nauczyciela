-- Phase 22 (C2, 2026-12-10): a rozkład for a class without a timetable, as in the pilot teacher's prototype
-- ("Liczba godzin w semestrze", no dates). Its lessons have numbers only; when the class gets a
-- timetable, saving the class lays them on its dates.
ALTER TABLE lessons ALTER COLUMN date DROP NOT NULL;

-- The semester's hours the teacher gave for a class without lessons in its calendar (NULL when the
-- calendar gives them).
ALTER TABLE programmes ADD COLUMN hours int CHECK (hours IS NULL OR hours BETWEEN 1 AND 400);
