-- Phase 03: programmes (one per class), generated lessons and generation jobs.
CREATE TABLE programmes (
    id          uuid PRIMARY KEY,
    school_id   uuid NOT NULL REFERENCES schools(id),
    class_id    uuid NOT NULL UNIQUE REFERENCES classes(id) ON DELETE CASCADE,
    prompt      text NOT NULL,
    status      text NOT NULL CHECK (status IN ('draft', 'outline_ready', 'approved', 'lessons_ready')),
    outline     jsonb,
    created_at  timestamptz NOT NULL DEFAULT now(),
    updated_at  timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE lessons (
    id            uuid PRIMARY KEY,
    school_id     uuid NOT NULL REFERENCES schools(id),
    programme_id  uuid NOT NULL REFERENCES programmes(id) ON DELETE CASCADE,
    seq           integer NOT NULL,
    period_index  integer NOT NULL,
    date          date NOT NULL,
    unit_index    integer NOT NULL,
    topic         text NOT NULL,
    objectives    jsonb NOT NULL DEFAULT '[]',
    activities    text NOT NULL DEFAULT '',
    homework      text,
    ai_generated  boolean NOT NULL DEFAULT true,
    edited        boolean NOT NULL DEFAULT false,
    updated_at    timestamptz NOT NULL DEFAULT now(),
    UNIQUE (programme_id, seq)
);

CREATE TABLE generation_jobs (
    id            uuid PRIMARY KEY,
    school_id     uuid NOT NULL REFERENCES schools(id),
    programme_id  uuid NOT NULL REFERENCES programmes(id) ON DELETE CASCADE,
    stage         text NOT NULL CHECK (stage IN ('outline', 'lessons')),
    unit_index    integer,
    status        text NOT NULL CHECK (status IN ('queued', 'running', 'done', 'failed')),
    error         text,
    attempts      integer NOT NULL DEFAULT 0,
    tokens_in     bigint NOT NULL DEFAULT 0,
    tokens_out    bigint NOT NULL DEFAULT 0,
    created_at    timestamptz NOT NULL DEFAULT now(),
    updated_at    timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX generation_jobs_queue_idx ON generation_jobs(status, created_at);
CREATE INDEX generation_jobs_programme_idx ON generation_jobs(programme_id);

ALTER TABLE programmes ENABLE ROW LEVEL SECURITY;
ALTER TABLE lessons ENABLE ROW LEVEL SECURITY;
ALTER TABLE generation_jobs ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant ON programmes USING (app_bypass() OR school_id = app_school());
CREATE POLICY tenant ON lessons USING (app_bypass() OR school_id = app_school());
CREATE POLICY tenant ON generation_jobs USING (app_bypass() OR school_id = app_school());
