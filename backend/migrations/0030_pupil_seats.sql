-- Phase 23 Stage 2, step H2 (the user, 2026-12-11: "Register no. + PIN"): pupils of a class by
-- their register number, each with a 4-digit PIN the teacher prints on a slip. No name and nothing
-- else about the pupil: the teacher matches the number in the school's e-register. A pupil's
-- session (after class code + number + PIN) is a random token, stored hashed, for one day.
-- Homework and hand-ins (H3-H5) hang on `pupil_seats`; deleting a number deletes its work.
CREATE TABLE pupil_seats (
    id          uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    school_id   uuid NOT NULL REFERENCES schools(id),
    class_id    uuid NOT NULL REFERENCES classes(id) ON DELETE CASCADE,
    number      smallint NOT NULL CHECK (number BETWEEN 1 AND 60),
    pin_hash    text NOT NULL,
    created_at  timestamptz NOT NULL DEFAULT now(),
    UNIQUE (class_id, number)
);

CREATE TABLE pupil_sessions (
    token_hash  bytea PRIMARY KEY,
    school_id   uuid NOT NULL REFERENCES schools(id),
    seat_id     uuid NOT NULL REFERENCES pupil_seats(id) ON DELETE CASCADE,
    expires_at  timestamptz NOT NULL,
    created_at  timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX pupil_sessions_seat_idx ON pupil_sessions(seat_id);

ALTER TABLE pupil_seats ENABLE ROW LEVEL SECURITY;
ALTER TABLE pupil_sessions ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant ON pupil_seats USING (app_bypass() OR school_id = app_school());
CREATE POLICY tenant ON pupil_sessions USING (app_bypass() OR school_id = app_school());
