-- Phase 23 Stage 2, steps H3-H5: homework of a class and the pupils' hand-ins.
--
-- A homework comes from a ready pack's karta pracy, kartkówka or sprawdzian, or from an exam the
-- teacher loads ("Wczytaj egzamin"). `content` is what pupils see ({intro, variants, scale} -
-- no answers); `answer_key` is the teacher's only and never leaves the teacher's API. It is a
-- draft until "Zadaj" (`given_at`); pupils see it from `opens_at` to `closes_at`, with an optional
-- time limit from the pupil's own start (`minutes`).
CREATE TABLE homework (
    id           uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    school_id    uuid NOT NULL REFERENCES schools(id),
    class_id     uuid NOT NULL REFERENCES classes(id) ON DELETE CASCADE,
    design_id    uuid REFERENCES lesson_designs(id) ON DELETE SET NULL,
    source       text NOT NULL CHECK (source IN ('worksheet', 'quiz', 'test', 'exam')),
    title        text NOT NULL,
    content      jsonb NOT NULL,
    answer_key   jsonb NOT NULL,
    opens_at     timestamptz,
    closes_at    timestamptz,
    minutes      smallint CHECK (minutes BETWEEN 1 AND 300),
    block_paste  boolean NOT NULL DEFAULT true,
    given_at     timestamptz,
    created_by   uuid NOT NULL REFERENCES users(id),
    created_at   timestamptz NOT NULL DEFAULT now(),
    updated_at   timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX homework_class_idx ON homework(class_id, created_at);

-- One pupil's work on one homework: their group (A/B by register number), the server's start and
-- deadline (start + minutes, at most `closes_at`), the answers saved as they write, the hand-in,
-- the automatic check, the assistant's draft grade and the teacher's returned grade.
CREATE TABLE homework_submissions (
    id            uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    school_id     uuid NOT NULL REFERENCES schools(id),
    homework_id   uuid NOT NULL REFERENCES homework(id) ON DELETE CASCADE,
    seat_id       uuid NOT NULL REFERENCES pupil_seats(id) ON DELETE CASCADE,
    variant       text NOT NULL,
    started_at    timestamptz NOT NULL DEFAULT now(),
    due_at        timestamptz NOT NULL,
    answers       jsonb NOT NULL DEFAULT '{}'::jsonb,
    saved_at      timestamptz,
    submitted_at  timestamptz,
    checked       jsonb,
    draft         jsonb,
    feedback      text,
    mark          text,
    task_notes    jsonb,
    returned_at   timestamptz,
    UNIQUE (homework_id, seat_id)
);
CREATE INDEX homework_submissions_seat_idx ON homework_submissions(seat_id);

ALTER TABLE homework ENABLE ROW LEVEL SECURITY;
ALTER TABLE homework_submissions ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant ON homework USING (app_bypass() OR school_id = app_school());
CREATE POLICY tenant ON homework_submissions USING (app_bypass() OR school_id = app_school());
