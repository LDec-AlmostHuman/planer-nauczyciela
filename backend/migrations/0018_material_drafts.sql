-- Phase 21 (the user: "approve / modify / regenerate until 'generate the final documents'";
-- errors must show during the session, not only when the documents are made):
-- * every material is a draft until the teacher approves it; any later change makes it a draft
--   again (`approved`);
-- * each material's documents are built in memory after every change, and a failure is kept
--   on the material (`doc_error`, `{file, detail}`) - `doc_checked_at` is the `updated_at` of
--   the content that was checked;
-- * `final_at`: when "Generuj dokumenty końcowe" last built the whole pack.
ALTER TABLE lesson_materials ADD COLUMN approved boolean NOT NULL DEFAULT false;
ALTER TABLE lesson_materials ADD COLUMN doc_error jsonb;
ALTER TABLE lesson_materials ADD COLUMN doc_checked_at timestamptz;
ALTER TABLE lesson_designs ADD COLUMN final_at timestamptz;
