-- Phase 23 Stage 3, step A5 (the user, 2026-12-12: in "Nowa praca" a switch "dostosuj do uczniów"):
-- the tasks of a homework reworded for one pupil, approved by the teacher before the pupil gets them.

ALTER TABLE homework
    ADD COLUMN adapt boolean NOT NULL DEFAULT false,
    -- Added to the time limit of pupils with "więcej czasu"; NULL - nothing added.
    ADD COLUMN extra_minutes smallint CHECK (extra_minutes BETWEEN 0 AND 300);

-- The pupil's own tasks as they were at "Rozpocznij" ([{n, kind, text, ...}]); NULL - the class's.
-- A copy: what the pupil saw stays, whatever happens to the version later. The key is the class's.
ALTER TABLE homework_submissions ADD COLUMN own jsonb;

-- A version is of a lesson or of a homework; the queue, the list and the approval are the same.
-- Of a homework `materials` is [{kind: "homework", content: {tasks: [{n, instruction, steps, hints}]}}].
ALTER TABLE pupil_versions
    ALTER COLUMN design_id DROP NOT NULL,
    ADD COLUMN homework_id uuid REFERENCES homework(id) ON DELETE CASCADE,
    ADD CONSTRAINT pupil_versions_of_one CHECK (num_nonnulls(design_id, homework_id) = 1),
    ADD CONSTRAINT pupil_versions_seat_homework_key UNIQUE (seat_id, homework_id);
CREATE INDEX pupil_versions_homework_idx ON pupil_versions(homework_id);
