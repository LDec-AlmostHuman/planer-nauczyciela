-- Phase 23 Stage 3, step A4 (the user, 2026-12-12: a page per pupil and a 3-5 sentence summary "jak
-- się uczy" with suggestions, made on request; "the assistant suggests profile changes; the
-- teacher approves"): the last summary of one register number. The page's numbers are not kept
-- here - they are read from `pupil_activity`, `pupil_checks` and the homework each time.
--   suggestions  [{need, change: add|remove, reason, state: open|accepted|dismissed}]
CREATE TABLE pupil_reports (
    seat_id      uuid PRIMARY KEY REFERENCES pupil_seats(id) ON DELETE CASCADE,
    school_id    uuid NOT NULL REFERENCES schools(id),
    summary      text NOT NULL,
    suggestions  jsonb NOT NULL DEFAULT '[]',
    made_at      timestamptz NOT NULL DEFAULT now()
);

ALTER TABLE pupil_reports ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant ON pupil_reports USING (app_bypass() OR school_id = app_school());
