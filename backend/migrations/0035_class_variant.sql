-- Phase 25 stage 3b (2026-12-11): the official variant of a class's podstawa ("Wariant") -
-- język obcy nowożytny III.1, III.DJ, III.2.0, III.2; łaciński from the start or continued
-- (catalog::variants). Null for a subject without variants, and for a class saved before the
-- field: it follows the subject's first variant.
ALTER TABLE classes ADD COLUMN variant text;
