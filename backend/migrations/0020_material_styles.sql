-- Phase 21 (the pilot teacher: "wybierz wzór", "Jak ma wyglądać karta pracy?"): the wzór of each material
-- the teacher last chose (a preset and their own words), by kind - the default for the next
-- lesson. The lesson's own choice is kept in its settings.
ALTER TABLE users ADD COLUMN material_styles jsonb NOT NULL DEFAULT '{}';
