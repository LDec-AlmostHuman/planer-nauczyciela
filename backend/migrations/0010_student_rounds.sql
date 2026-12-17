-- Phase 11: co-creation with students (compliance register CR-04, FEATURE_STUDENT_INPUT).
-- Anonymous answers to one teacher question per design: no accounts, no names, PII-scrubbed text;
-- raw answers are deleted 30 days after the round closed (the design keeps only a summary).
ALTER TABLE lesson_designs DROP CONSTRAINT lesson_designs_status_check;
ALTER TABLE lesson_designs ADD CONSTRAINT lesson_designs_status_check
    CHECK (status IN ('collecting', 'draft', 'proposed', 'approved', 'materials_ready'));

CREATE TABLE student_rounds (
    design_id        uuid PRIMARY KEY REFERENCES lesson_designs(id) ON DELETE CASCADE,
    school_id        uuid NOT NULL REFERENCES schools(id),
    token            text NOT NULL UNIQUE,
    question         text NOT NULL,
    options          jsonb NOT NULL DEFAULT '[]',
    ask_preferences  boolean NOT NULL DEFAULT true,
    closes_at        timestamptz NOT NULL,
    closed_at        timestamptz,
    created_at       timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE student_responses (
    id           uuid PRIMARY KEY,
    design_id    uuid NOT NULL REFERENCES student_rounds(design_id) ON DELETE CASCADE,
    school_id    uuid NOT NULL REFERENCES schools(id),
    question     text,
    choices      jsonb NOT NULL DEFAULT '[]',
    preferences  jsonb NOT NULL DEFAULT '[]',
    hidden       boolean NOT NULL DEFAULT false,
    created_at   timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX student_responses_design_idx ON student_responses(design_id, created_at);

ALTER TABLE student_rounds ENABLE ROW LEVEL SECURITY;
ALTER TABLE student_responses ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant ON student_rounds USING (app_bypass() OR school_id = app_school());
CREATE POLICY tenant ON student_responses USING (app_bypass() OR school_id = app_school());
