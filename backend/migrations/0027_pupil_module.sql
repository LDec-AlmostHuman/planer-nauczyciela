-- Phase 23 Stage 1 (the pilot teacher's prototype, the pupils' side; FEATURE_PUPIL_MODULE): lessons shared
-- with a class by a class code. Pupils have no accounts, and nothing here is about a pupil - no
-- name, IP, device or answer. A class has one code (renewed or switched off by the teacher, with
-- an optional expiry) and an optional meeting link ("Sala lekcyjna"). A shared lesson keeps the
-- pupils' view of its materials as it was shared (`materials`, teacher-only fields removed), so a
-- later edit reaches pupils only with "Zaktualizuj"; `opens` is a count, nothing else.
CREATE TABLE class_codes (
    class_id     uuid PRIMARY KEY REFERENCES classes(id) ON DELETE CASCADE,
    school_id    uuid NOT NULL REFERENCES schools(id),
    code         text NOT NULL UNIQUE,
    active       boolean NOT NULL DEFAULT true,
    expires_at   timestamptz,
    meeting_url  text,
    created_at   timestamptz NOT NULL DEFAULT now(),
    updated_at   timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE shared_lessons (
    design_id    uuid PRIMARY KEY REFERENCES lesson_designs(id) ON DELETE CASCADE,
    school_id    uuid NOT NULL REFERENCES schools(id),
    class_id     uuid NOT NULL REFERENCES classes(id) ON DELETE CASCADE,
    topic        text NOT NULL,
    materials    jsonb NOT NULL,
    shared_at    timestamptz NOT NULL DEFAULT now(),
    opens        integer NOT NULL DEFAULT 0
);
CREATE INDEX shared_lessons_class_idx ON shared_lessons(class_id, shared_at);

ALTER TABLE class_codes ENABLE ROW LEVEL SECURITY;
ALTER TABLE shared_lessons ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant ON class_codes USING (app_bypass() OR school_id = app_school());
CREATE POLICY tenant ON shared_lessons USING (app_bypass() OR school_id = app_school());
