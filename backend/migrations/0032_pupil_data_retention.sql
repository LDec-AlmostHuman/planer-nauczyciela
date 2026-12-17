-- Phase 23 Stage 2, step H6 (2026-12-11): pupils' data kept with the teacher's approval.
-- The user: "teacher should approve deleting it, so automatic, but needs to mention it. Otherwise it
-- stays and when logged in should remind every 30 days." Planer never deletes pupils' numbers, PINs,
-- homework and hand-ins by itself: from 60 days after the school year's end (31 August) the
-- teacher is asked at login; "Zostaw" sets this date 30 days ahead, "Usuń" deletes and clears it.
-- NULL: not asked yet (the question comes from the school year's end + 60 days).
ALTER TABLE classes ADD COLUMN pupil_data_remind_after date;
