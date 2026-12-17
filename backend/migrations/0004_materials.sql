-- Phase 05: unit materials (student pack, plan wynikowy, support part); jobs gain stage 'materials'.
CREATE TABLE unit_materials (
    id            uuid PRIMARY KEY,
    school_id     uuid NOT NULL REFERENCES schools(id),
    programme_id  uuid NOT NULL REFERENCES programmes(id) ON DELETE CASCADE,
    unit_index    integer NOT NULL,
    content       jsonb NOT NULL,
    ai_generated  boolean NOT NULL DEFAULT true,
    edited        boolean NOT NULL DEFAULT false,
    updated_at    timestamptz NOT NULL DEFAULT now(),
    UNIQUE (programme_id, unit_index)
);
ALTER TABLE unit_materials ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant ON unit_materials USING (app_bypass() OR school_id = app_school());

ALTER TABLE generation_jobs DROP CONSTRAINT generation_jobs_stage_check;
ALTER TABLE generation_jobs ADD CONSTRAINT generation_jobs_stage_check
    CHECK (stage IN ('outline', 'lessons', 'materials'));
