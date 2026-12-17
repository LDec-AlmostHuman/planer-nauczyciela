-- Phase 21 (the pilot teacher's nine materials): the pupils' note, the test (sprawdzian), the exit ticket
-- and the spreadsheet join the stored kinds. The answer key is built from the worksheet, the
-- quiz and the test whenever it is shown or downloaded, so it is never stored and is not
-- listed. The vademecum stays for the lessons that already have one.
ALTER TABLE lesson_materials DROP CONSTRAINT lesson_materials_kind_check;
ALTER TABLE lesson_materials ADD CONSTRAINT lesson_materials_kind_check
    CHECK (kind IN ('scenario', 'presentation', 'worksheet', 'vademecum', 'quiz', 'animation',
                    'note', 'test', 'exit_ticket', 'spreadsheet'));
