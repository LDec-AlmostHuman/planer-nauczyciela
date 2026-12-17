-- Phase 21 (2026-12-10, the pilot teacher: "Prostota - tylko niezbędne funkcje", the user: "guide from very
-- simple to very advanced"): how much of the studio a user sees. `simple` shows only what the pilot teacher
-- listed; `advanced` shows everything there was before Phase 21. Switched in the header.
ALTER TABLE users ADD COLUMN ui_level text NOT NULL DEFAULT 'simple'
    CHECK (ui_level IN ('simple', 'standard', 'advanced'));
