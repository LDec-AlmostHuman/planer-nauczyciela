-- Phase 17 (the pilot teacher's own rozkład, 2026-11-10): a plan created from the teacher's imported topic list
-- is filled in by the AI unit by unit with the topics kept - a new job stage `fill`.
ALTER TABLE generation_jobs DROP CONSTRAINT generation_jobs_stage_check;
ALTER TABLE generation_jobs ADD CONSTRAINT generation_jobs_stage_check
    CHECK (stage IN ('outline', 'lessons', 'materials', 'fill'));
