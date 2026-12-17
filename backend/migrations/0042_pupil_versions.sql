-- Phase 23 Stage 3, step A3 (the user, 2026-12-12: "one version per pupil", queued when a lesson is
-- shared, approved by the teacher): a pupil's own version of a shared lesson's study set.

-- The study set as shared, with the teacher's fields (the answers): what the versions are made
-- from. `shared_lessons.materials` has the pupils' view only. It stays when sharing is withdrawn,
-- so sharing the same lesson again keeps the versions already made and approved.
CREATE TABLE lesson_studies (
    design_id   uuid PRIMARY KEY REFERENCES lesson_designs(id) ON DELETE CASCADE,
    school_id   uuid NOT NULL REFERENCES schools(id),
    -- [{kind, content}] of note, examples, worksheet, exit_ticket - those the lesson has.
    materials   jsonb NOT NULL,
    updated_at  timestamptz NOT NULL DEFAULT now()
);

-- One row per register number and lesson, also the job that makes it (the worker takes one
-- material at a time, so a teacher's lesson does not wait for a whole class of versions). A new
-- version is a new row: a job still running for the old one then writes nowhere.
CREATE TABLE pupil_versions (
    id          uuid PRIMARY KEY,
    school_id   uuid NOT NULL REFERENCES schools(id),
    seat_id     uuid NOT NULL REFERENCES pupil_seats(id) ON DELETE CASCADE,
    design_id   uuid NOT NULL REFERENCES lesson_designs(id) ON DELETE CASCADE,
    -- paste: waits for the answer from the teacher's own chat.
    status      text NOT NULL DEFAULT 'queued'
                CHECK (status IN ('queued', 'running', 'paste', 'done', 'failed')),
    -- What the version is made for: the profile at that time.
    needs       text[] NOT NULL DEFAULT '{}',
    note        text NOT NULL DEFAULT '',
    choices     jsonb,
    -- [{kind, content}] made so far, with the answers (the version's key).
    materials   jsonb NOT NULL DEFAULT '[]',
    -- The pupil sees it from now on; NULL - still the class's version.
    approved_at timestamptz,
    error       text,
    -- Why the chat's answer was not taken.
    chat_error  text,
    attempts    integer NOT NULL DEFAULT 0,
    -- Waits for the AI provider's limit or credit (as `studio_jobs`).
    not_before  timestamptz,
    paused      text,
    tokens_in   bigint NOT NULL DEFAULT 0,
    tokens_out  bigint NOT NULL DEFAULT 0,
    created_at  timestamptz NOT NULL DEFAULT now(),
    updated_at  timestamptz NOT NULL DEFAULT now(),
    UNIQUE (seat_id, design_id)
);
CREATE INDEX pupil_versions_design_idx ON pupil_versions(design_id);
CREATE INDEX pupil_versions_queue_idx ON pupil_versions(created_at) WHERE status = 'queued';

ALTER TABLE lesson_studies ENABLE ROW LEVEL SECURITY;
ALTER TABLE pupil_versions ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant ON lesson_studies USING (app_bypass() OR school_id = app_school());
CREATE POLICY tenant ON pupil_versions USING (app_bypass() OR school_id = app_school());
