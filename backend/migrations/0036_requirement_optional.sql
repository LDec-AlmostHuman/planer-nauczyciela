-- Phase 25 B2 (2026-12-12, the user: "Mark as optional"): a requirement the act leaves to the
-- teacher, with the act's own word - "fakultatywne" (fizyka's footnoted requirements, the
-- 2025-2026 texts' "Wymagania fakultatywne (nauczyciel realizuje przynajmniej jedno …)") or
-- "do wyboru" ("Wymagania do wyboru"). NULL: a requirement every class covers. Set by the import
-- from the converted file, also on a version loaded before this column (no class is notified:
-- the official text did not change).
ALTER TABLE curriculum_requirements ADD COLUMN optional text
    CHECK (optional IS NULL OR optional IN ('fakultatywne', 'do wyboru'));
