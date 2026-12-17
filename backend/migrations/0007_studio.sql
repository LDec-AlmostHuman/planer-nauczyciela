-- Phase 08: lesson studio. Class profile (anonymous - no student names), teacher's source library,
-- lesson designs with their proposal and materials, and a job queue for studio generation.
ALTER TABLE classes ADD COLUMN studio_profile jsonb;

CREATE TABLE teacher_sources (
    id          uuid PRIMARY KEY,
    school_id   uuid NOT NULL REFERENCES schools(id),
    teacher_id  uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    kind        text NOT NULL CHECK (kind IN ('text', 'file', 'link')),
    title       text NOT NULL,
    url         text,
    file_name   text,
    content     text NOT NULL DEFAULT '',
    created_at  timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX teacher_sources_teacher_idx ON teacher_sources(teacher_id);

CREATE TABLE lesson_designs (
    id          uuid PRIMARY KEY,
    school_id   uuid NOT NULL REFERENCES schools(id),
    teacher_id  uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    class_id    uuid REFERENCES classes(id) ON DELETE SET NULL,
    lesson_id   uuid REFERENCES lessons(id) ON DELETE SET NULL,
    input       jsonb NOT NULL,
    status      text NOT NULL CHECK (status IN ('draft', 'proposed', 'approved', 'materials_ready')),
    proposal    jsonb,
    variants    jsonb NOT NULL DEFAULT '[]',
    created_at  timestamptz NOT NULL DEFAULT now(),
    updated_at  timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX lesson_designs_teacher_idx ON lesson_designs(teacher_id, created_at);

CREATE TABLE lesson_materials (
    design_id     uuid NOT NULL REFERENCES lesson_designs(id) ON DELETE CASCADE,
    school_id     uuid NOT NULL REFERENCES schools(id),
    kind          text NOT NULL CHECK (kind IN ('scenario', 'presentation', 'worksheet', 'vademecum', 'quiz')),
    content       jsonb NOT NULL,
    ai_generated  boolean NOT NULL DEFAULT true,
    edited        boolean NOT NULL DEFAULT false,
    updated_at    timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (design_id, kind)
);

CREATE TABLE studio_jobs (
    id          uuid PRIMARY KEY,
    school_id   uuid NOT NULL REFERENCES schools(id),
    design_id   uuid NOT NULL REFERENCES lesson_designs(id) ON DELETE CASCADE,
    stage       text NOT NULL CHECK (stage IN ('proposal', 'material')),
    kind        text,
    instruction jsonb,
    status      text NOT NULL CHECK (status IN ('queued', 'running', 'done', 'failed')),
    error       text,
    attempts    integer NOT NULL DEFAULT 0,
    tokens_in   bigint NOT NULL DEFAULT 0,
    tokens_out  bigint NOT NULL DEFAULT 0,
    created_at  timestamptz NOT NULL DEFAULT now(),
    updated_at  timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX studio_jobs_queue_idx ON studio_jobs(status, created_at);

ALTER TABLE teacher_sources ENABLE ROW LEVEL SECURITY;
ALTER TABLE lesson_designs ENABLE ROW LEVEL SECURITY;
ALTER TABLE lesson_materials ENABLE ROW LEVEL SECURITY;
ALTER TABLE studio_jobs ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant ON teacher_sources USING (app_bypass() OR school_id = app_school());
CREATE POLICY tenant ON lesson_designs USING (app_bypass() OR school_id = app_school());
CREATE POLICY tenant ON lesson_materials USING (app_bypass() OR school_id = app_school());
CREATE POLICY tenant ON studio_jobs USING (app_bypass() OR school_id = app_school());
