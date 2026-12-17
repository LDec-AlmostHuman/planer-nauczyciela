-- Phase 25 B3 (2026-12-12, the user: "Yes, for the assistant"): a podstawa's reading lists, word for
-- word - polski's "Lektura obowiązkowa" and "Przykładowe lektury uzupełniające", kaszubski's "Lista
-- lektur", łacina's "Kanon tekstów", etyka's and filozofia's (domain::plan::readings). Groups with
-- their items, as the document's headings are kept (0033): read whole, never queried by item. A
-- document loaded before gets them when its file is imported again.
ALTER TABLE curriculum_documents ADD COLUMN readings jsonb NOT NULL DEFAULT '[]'::jsonb;
