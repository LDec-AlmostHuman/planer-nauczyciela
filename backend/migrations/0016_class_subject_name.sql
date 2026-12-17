-- Phase 21 (2026-12-10, the pilot teacher: "Przedmiot – tu nauczyciel wpisuje"): the subject as the teacher
-- names it, e.g. "Kampanie reklamowe". `subject` stays the catalog code the podstawa is found by
-- (a vocational class keeps `marketing_reklama`); NULL when the catalog name is enough.
ALTER TABLE classes ADD COLUMN subject_name text;
