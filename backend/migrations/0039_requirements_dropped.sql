-- Phase 25 B6 (2026-12-12; the user: "Drop, offer the map"): a plan moved to the next school year
-- onto the new primary text came without its lessons' requirements (the same codes name other
-- requirements there). The plan offers "Przypisz wymagania z nowej podstawy" while this is set;
-- queueing the map or "Nie teraz" clears it.
ALTER TABLE programmes ADD COLUMN requirements_dropped boolean NOT NULL DEFAULT false;

-- The stage that matches the requirements to a dział's lessons as they are.
ALTER TABLE generation_jobs DROP CONSTRAINT generation_jobs_stage_check;
ALTER TABLE generation_jobs ADD CONSTRAINT generation_jobs_stage_check
    CHECK (stage IN ('outline', 'lessons', 'materials', 'fill', 'requirements'));
