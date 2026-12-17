-- Phase 25 B4 (2026-12-12): "Działy w tym roku" - the działy of its podstawa a class covers this
-- school year, with the document they were chosen for: {"document": "lo/historia", "codes":
-- ["I", "II", …]} (`domain::plan::dzialy::ChosenDzialy`). Null: every dział. A class copied to
-- the next school year starts with null - the next year covers other działy.
ALTER TABLE classes ADD COLUMN dzialy jsonb;
