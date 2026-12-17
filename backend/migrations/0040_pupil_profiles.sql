-- Phase 23 Stage 3, step A1 (the user, 2026-12-12: the teacher ticks the zalecenia per register
-- number; the pupil's own choices are kept with the number): what helps a pupil learn. What to
-- do, never the orzeczenie or a diagnosis, and no name - the profile hangs on the register number
-- and goes with it (`pupil_seats`, so also with "Usuń dane uczniów").
--   needs    the teacher's zalecenia (codes of `domain::adapt::profile::NEEDS`)
--   note     the teacher's short note, e.g. "pracuje wolniej po przerwie"
--   choices  the pupil's "Jak chcesz się uczyć?" saved when signed in; NULL - not chosen yet
CREATE TABLE pupil_profiles (
    seat_id     uuid PRIMARY KEY REFERENCES pupil_seats(id) ON DELETE CASCADE,
    school_id   uuid NOT NULL REFERENCES schools(id),
    needs       text[] NOT NULL DEFAULT '{}',
    note        text NOT NULL DEFAULT '' CHECK (char_length(note) <= 300),
    choices     jsonb,
    updated_at  timestamptz NOT NULL DEFAULT now()
);

ALTER TABLE pupil_profiles ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant ON pupil_profiles USING (app_bypass() OR school_id = app_school());
