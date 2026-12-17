-- Phase 09: package consistency. Version history of materials and proposals (undo/restore),
-- locks on whole materials and single items, impacts left by the last edit, AI review result,
-- and two more studio job stages (single item, review).
CREATE TABLE lesson_material_versions (
    id          uuid PRIMARY KEY,
    design_id   uuid NOT NULL REFERENCES lesson_designs(id) ON DELETE CASCADE,
    school_id   uuid NOT NULL REFERENCES schools(id),
    kind        text NOT NULL,
    content     jsonb NOT NULL,
    source      text NOT NULL CHECK (source IN ('ai', 'teacher', 'restore')),
    created_at  timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX lesson_material_versions_idx ON lesson_material_versions(design_id, kind, created_at);

CREATE TABLE lesson_design_versions (
    id          uuid PRIMARY KEY,
    design_id   uuid NOT NULL REFERENCES lesson_designs(id) ON DELETE CASCADE,
    school_id   uuid NOT NULL REFERENCES schools(id),
    proposal    jsonb NOT NULL,
    source      text NOT NULL CHECK (source IN ('ai', 'teacher', 'restore')),
    created_at  timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX lesson_design_versions_idx ON lesson_design_versions(design_id, created_at);

ALTER TABLE lesson_materials ADD COLUMN locked boolean NOT NULL DEFAULT false;
ALTER TABLE lesson_materials ADD COLUMN locked_items jsonb NOT NULL DEFAULT '[]';
ALTER TABLE lesson_designs ADD COLUMN impacts jsonb NOT NULL DEFAULT '[]';
ALTER TABLE lesson_designs ADD COLUMN review jsonb;
ALTER TABLE lesson_designs ADD COLUMN proposal_edited boolean NOT NULL DEFAULT false;

ALTER TABLE studio_jobs DROP CONSTRAINT studio_jobs_stage_check;
ALTER TABLE studio_jobs ADD CONSTRAINT studio_jobs_stage_check
    CHECK (stage IN ('proposal', 'material', 'item', 'review'));

ALTER TABLE lesson_material_versions ENABLE ROW LEVEL SECURITY;
ALTER TABLE lesson_design_versions ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant ON lesson_material_versions USING (app_bypass() OR school_id = app_school());
CREATE POLICY tenant ON lesson_design_versions USING (app_bypass() OR school_id = app_school());
