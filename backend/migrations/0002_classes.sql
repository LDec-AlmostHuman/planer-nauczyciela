-- Phase 02: classes with the teacher-entered calendar (dates, lesson pattern, breaks).
CREATE TABLE classes (
    id                  uuid PRIMARY KEY,
    school_id           uuid NOT NULL REFERENCES schools(id),
    teacher_id          uuid NOT NULL REFERENCES users(id),
    name                text NOT NULL,
    subject             text NOT NULL,
    school_type         text NOT NULL,
    study_form          text NOT NULL,
    grade               smallint NOT NULL,
    profile             text,
    qualification       text,
    voivodeship         text NOT NULL,
    school_year         text NOT NULL,
    cohort              text NOT NULL CHECK (cohort IN ('sep', 'feb')),
    graduating          boolean NOT NULL DEFAULT false,
    curriculum_version  text,
    calendar            jsonb NOT NULL,
    created_at          timestamptz NOT NULL DEFAULT now(),
    updated_at          timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX classes_school_idx ON classes(school_id);
CREATE INDEX classes_teacher_idx ON classes(teacher_id);

ALTER TABLE classes ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant ON classes USING (app_bypass() OR school_id = app_school());
