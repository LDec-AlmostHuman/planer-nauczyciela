-- Phase 22 (the pilot teacher's prototype, its "Pakiet lekcji"): the examples with a case study
-- and the class-wide adapted version join the stored kinds. The study note's paragraphs, the
-- worksheet's parts, minutes and points and the review's check question are fields inside the
-- content (JSON), so the older materials need no change.
ALTER TABLE lesson_materials DROP CONSTRAINT lesson_materials_kind_check;
ALTER TABLE lesson_materials ADD CONSTRAINT lesson_materials_kind_check
    CHECK (kind IN ('scenario', 'presentation', 'worksheet', 'vademecum', 'quiz', 'animation',
                    'note', 'test', 'exit_ticket', 'spreadsheet', 'examples', 'adapted'));
