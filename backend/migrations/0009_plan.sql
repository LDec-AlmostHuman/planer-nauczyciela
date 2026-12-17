-- Phase 10: year plan 2.0. Lesson status and requirement tags, inserted repeat lessons, the
-- programme's reserve target and lost slots (reflow), and versioned podstawa programowa with
-- per-programme update notifications.
ALTER TABLE lessons ADD COLUMN status text NOT NULL DEFAULT 'planned' CHECK (status IN ('planned', 'done', 'revisit'));
ALTER TABLE lessons ADD COLUMN status_note text;
ALTER TABLE lessons ADD COLUMN requirements jsonb NOT NULL DEFAULT '[]';
ALTER TABLE lessons ADD COLUMN added boolean NOT NULL DEFAULT false;
-- seq stays UNIQUE (programme_id, seq) - it is the ON CONFLICT target of generated lessons; inserts
-- renumber in two steps through negative values instead of a deferred constraint.

ALTER TABLE programmes ADD COLUMN reserve integer NOT NULL DEFAULT 0 CHECK (reserve >= 0);
ALTER TABLE programmes ADD COLUMN lost_slots jsonb NOT NULL DEFAULT '[]';

-- Reference data (not per school): official documents are converted, checked and imported.
CREATE TABLE curriculum_documents (
    id           uuid PRIMARY KEY,
    subject      text NOT NULL,
    school_type  text NOT NULL,
    version      text NOT NULL,
    title        text NOT NULL,
    source_url   text NOT NULL,
    published    date NOT NULL,
    imported_at  timestamptz NOT NULL DEFAULT now(),
    UNIQUE (subject, school_type, version)
);

CREATE TABLE curriculum_requirements (
    document_id  uuid NOT NULL REFERENCES curriculum_documents(id) ON DELETE CASCADE,
    code         text NOT NULL,
    text         text NOT NULL,
    PRIMARY KEY (document_id, code)
);

CREATE TABLE curriculum_updates (
    id            uuid PRIMARY KEY,
    school_id     uuid NOT NULL REFERENCES schools(id),
    programme_id  uuid NOT NULL REFERENCES programmes(id) ON DELETE CASCADE,
    document_id   uuid NOT NULL REFERENCES curriculum_documents(id) ON DELETE CASCADE,
    diff          jsonb NOT NULL,
    affected      jsonb NOT NULL,
    status        text NOT NULL DEFAULT 'pending' CHECK (status IN ('pending', 'approved', 'dismissed')),
    created_at    timestamptz NOT NULL DEFAULT now(),
    decided_at    timestamptz,
    UNIQUE (programme_id, document_id)
);

ALTER TABLE curriculum_updates ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant ON curriculum_updates USING (app_bypass() OR school_id = app_school());
