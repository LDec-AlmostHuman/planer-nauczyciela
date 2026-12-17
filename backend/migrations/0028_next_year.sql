-- Phase 24 D (Phase 20 revision 2, item 15; the user, 2026-12-11): a class moved to the next
-- school year, and archived classes.
--
-- `moved_to`: the old class points to its copy for the next school year. Deleting the copy clears
-- it, so the old class can be moved again. The old class stays a normal, editable class; it shows
-- a notice about its new version until the teacher archives it, removes it, or keeps it
-- ("Zostaw" sets `moved_notice_hidden`).
-- `archived_at`: an archived class leaves the lists and the pickers; the "Archiwum" section of the
-- class list shows it again, still editable.
ALTER TABLE classes ADD COLUMN moved_to uuid REFERENCES classes(id) ON DELETE SET NULL;
ALTER TABLE classes ADD COLUMN moved_notice_hidden boolean NOT NULL DEFAULT false;
ALTER TABLE classes ADD COLUMN archived_at timestamptz;
