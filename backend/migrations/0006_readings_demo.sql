-- Phase 07: optional set reading (lektura) per lesson; demo-only class roster.
ALTER TABLE lessons ADD COLUMN reading text;
-- Demo only: fictional student names for the showcase class, set exclusively by `portalctl seed-demo`.
-- Real classes never store student data (RODO decision, Phase 00).
ALTER TABLE classes ADD COLUMN demo_roster jsonb;
