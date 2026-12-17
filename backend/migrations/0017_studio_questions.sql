-- Phase 21 (the user: "loop of questions before the first prompt"): a studio job that asks the
-- teacher up to three questions before the first proposal, and the design waiting for the
-- answers (`questions`). The questions and answers are kept in the design's input
-- (`clarifications`), like the students' answers.
ALTER TABLE studio_jobs DROP CONSTRAINT studio_jobs_stage_check;
ALTER TABLE studio_jobs ADD CONSTRAINT studio_jobs_stage_check
    CHECK (stage IN ('proposal', 'material', 'item', 'review', 'questions'));
ALTER TABLE lesson_designs DROP CONSTRAINT lesson_designs_status_check;
ALTER TABLE lesson_designs ADD CONSTRAINT lesson_designs_status_check
    CHECK (status IN ('collecting', 'questions', 'draft', 'proposed', 'approved', 'materials_ready'));
