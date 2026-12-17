-- Phase 24 E (Phase 20 revision 2, item 18; the user, 2026-12-11): the real school of a class.
-- A teacher on an individual licence may teach in several schools; the class's school is printed
-- on its documents in place of the licence's name (for an individual licence, the teacher's
-- name), and the class list groups by it. Optional for every licence.
ALTER TABLE classes ADD COLUMN school_name text;
