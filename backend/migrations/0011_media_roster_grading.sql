-- Phase 12: items that need a compliance review, each behind its own flag (off by default).
-- CR-03 multimedia: optional material kind `animation`; video metadata on link sources.
ALTER TABLE lesson_materials DROP CONSTRAINT lesson_materials_kind_check;
ALTER TABLE lesson_materials ADD CONSTRAINT lesson_materials_kind_check
    CHECK (kind IN ('scenario', 'presentation', 'worksheet', 'vademecum', 'quiz', 'animation'));
ALTER TABLE teacher_sources ADD COLUMN video jsonb;

-- CR-01 class roster: names and needs of students; only the class's teacher; never sent to AI;
-- deleted with the class, on request, and 60 days after the end of the class's school year.
CREATE TABLE class_students (
    id          uuid PRIMARY KEY,
    school_id   uuid NOT NULL REFERENCES schools(id),
    class_id    uuid NOT NULL REFERENCES classes(id) ON DELETE CASCADE,
    name        text NOT NULL,
    needs       jsonb NOT NULL DEFAULT '[]',
    support     text NOT NULL DEFAULT 'none' CHECK (support IN ('none', 'light', 'strong')),
    ipet        boolean NOT NULL DEFAULT false,
    note        text,
    created_at  timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX class_students_class_idx ON class_students(class_id, name);

-- CR-02 grading (needs the roster): school scale, assessments, entries. No AI involved.
CREATE TABLE grading_scales (
    school_id   uuid PRIMARY KEY REFERENCES schools(id),
    name        text NOT NULL,
    rounding    text NOT NULL CHECK (rounding IN ('none', 'one_decimal', 'integer')),
    thresholds  jsonb NOT NULL,
    updated_at  timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE assessments (
    id          uuid PRIMARY KEY,
    school_id   uuid NOT NULL REFERENCES schools(id),
    class_id    uuid NOT NULL REFERENCES classes(id) ON DELETE CASCADE,
    title       text NOT NULL,
    date        date NOT NULL,
    category    text NOT NULL,
    area        text NOT NULL CHECK (area IN ('knowledge', 'participation')),
    kind        text NOT NULL CHECK (kind IN ('points', 'criterion', 'grade')),
    max_points  double precision,
    levels      jsonb NOT NULL DEFAULT '[]',
    weight      integer NOT NULL DEFAULT 1 CHECK (weight BETWEEN 1 AND 5),
    design_id   uuid REFERENCES lesson_designs(id) ON DELETE SET NULL,
    created_at  timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX assessments_class_idx ON assessments(class_id, date);

CREATE TABLE assessment_entries (
    assessment_id  uuid NOT NULL REFERENCES assessments(id) ON DELETE CASCADE,
    student_id     uuid NOT NULL REFERENCES class_students(id) ON DELETE CASCADE,
    school_id      uuid NOT NULL REFERENCES schools(id),
    state          text NOT NULL CHECK (state IN ('value', 'not_graded', 'absent', 'not_applicable')),
    points         double precision,
    level          integer,
    grade          text,
    comment        text,
    PRIMARY KEY (assessment_id, student_id)
);

ALTER TABLE class_students ENABLE ROW LEVEL SECURITY;
ALTER TABLE grading_scales ENABLE ROW LEVEL SECURITY;
ALTER TABLE assessments ENABLE ROW LEVEL SECURITY;
ALTER TABLE assessment_entries ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant ON class_students USING (app_bypass() OR school_id = app_school());
CREATE POLICY tenant ON grading_scales USING (app_bypass() OR school_id = app_school());
CREATE POLICY tenant ON assessments USING (app_bypass() OR school_id = app_school());
CREATE POLICY tenant ON assessment_entries USING (app_bypass() OR school_id = app_school());
