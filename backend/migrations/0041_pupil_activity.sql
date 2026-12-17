-- Phase 23 Stage 3, step A2 (the user, 2026-12-12: "Planer records what they do: time on each
-- part, which tabs, answers in 'Sprawdź, co potrafisz'"): what a signed-in pupil does in a lesson.
-- Nothing for a visit without signing in. Sums, not a log of clicks: one row per register number,
-- lesson, part and day, so a pupil's record stays small (and is capped, `db::adapt::activity`).
-- It goes with the number, and with the lesson when the teacher deletes it.
CREATE TABLE pupil_activity (
    seat_id     uuid NOT NULL REFERENCES pupil_seats(id) ON DELETE CASCADE,
    design_id   uuid NOT NULL REFERENCES lesson_designs(id) ON DELETE CASCADE,
    -- A material kind of the lesson ('note', 'worksheet' ...) or 'check' ("Sprawdź, co potrafisz").
    part        text NOT NULL,
    day         date NOT NULL,
    school_id   uuid NOT NULL REFERENCES schools(id),
    opens       integer NOT NULL DEFAULT 0,
    seconds     integer NOT NULL DEFAULT 0,
    PRIMARY KEY (seat_id, design_id, part, day)
);
CREATE INDEX pupil_activity_design_idx ON pupil_activity(design_id);

-- "Sprawdź, co potrafisz" of one lesson: how many tries the question took and whether the first
-- was right, and how much of "Czy potrafię...?" the pupil ticked. Not a grade.
CREATE TABLE pupil_checks (
    seat_id      uuid NOT NULL REFERENCES pupil_seats(id) ON DELETE CASCADE,
    design_id    uuid NOT NULL REFERENCES lesson_designs(id) ON DELETE CASCADE,
    school_id    uuid NOT NULL REFERENCES schools(id),
    tries        smallint NOT NULL DEFAULT 0,
    first_right  boolean,
    right_at     timestamptz,
    ticked       smallint NOT NULL DEFAULT 0,
    items        smallint NOT NULL DEFAULT 0,
    updated_at   timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (seat_id, design_id)
);
CREATE INDEX pupil_checks_design_idx ON pupil_checks(design_id);

ALTER TABLE pupil_activity ENABLE ROW LEVEL SECURITY;
ALTER TABLE pupil_checks ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant ON pupil_activity USING (app_bypass() OR school_id = app_school());
CREATE POLICY tenant ON pupil_checks USING (app_bypass() OR school_id = app_school());
