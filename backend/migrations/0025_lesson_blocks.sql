-- Phase 22 (C3, the pilot teacher's rozkład "Temat · 2 godz."): a topic of N hours is a block of N lessons,
-- one per hour and one slot each. Hours 2..N continue the topic of the lesson before; the plan
-- shows one card per topic and the studio prepares one pack for the block.
ALTER TABLE lessons ADD COLUMN cont boolean NOT NULL DEFAULT false;
COMMENT ON COLUMN lessons.cont IS 'Continues the topic of the lesson before (hour 2..N of a topic)';
