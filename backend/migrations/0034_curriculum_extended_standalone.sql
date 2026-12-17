-- Phase 25 (2026-12-11): biologia, chemia and fizyka (2018/467 Zał. 1 as replaced by 2024/1019)
-- give the zakres rozszerzony as a list of its own that restates the basic one, so a class taught
-- in the extended range follows that list alone. Polski, historia, geografia and the rest add it
-- to the basic list ("spełnia wymagania określone dla zakresu podstawowego, a ponadto"): false.
ALTER TABLE curriculum_documents ADD COLUMN extended_standalone boolean NOT NULL DEFAULT false;
