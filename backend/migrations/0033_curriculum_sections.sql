-- Phase 25 (2026-12-11): the official headings of a podstawa document ("I.1 Czytanie utworów
-- literackich"). A long list (język polski LO with zakres rozszerzony: 110 requirements, about
-- 5,000 Bielik tokens) does not fit a local model's prompt on the Mac (8k context); the prompts
-- then show these headings and the requirements nearest the task. Empty for a document converted
-- before them (technik reklamy - its qualification's part fits whole).
ALTER TABLE curriculum_documents ADD COLUMN sections jsonb NOT NULL DEFAULT '[]'::jsonb;
