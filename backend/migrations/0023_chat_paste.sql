-- Phase 22 (the pilot teacher's prototype: "Kopiuj polecenie → Otwórz ChatGPT → Wklej wynik"): a lesson can be
-- prepared in the teacher's own ChatGPT or Claude chat instead of by a model. Its jobs then wait
-- in the status `paste` with the task the gateway would get (`chat_task`, already scrubbed of
-- personal data) until the teacher pastes the chat's answer (`pasted`); the answer then runs
-- through the same pipeline as a model's. `chat_error` says why a pasted answer was not taken.
ALTER TABLE lesson_designs ADD COLUMN via_chat boolean NOT NULL DEFAULT false;

ALTER TABLE studio_jobs ADD COLUMN chat_path text;
ALTER TABLE studio_jobs ADD COLUMN chat_task jsonb;
ALTER TABLE studio_jobs ADD COLUMN pasted text;
ALTER TABLE studio_jobs ADD COLUMN chat_error text;
ALTER TABLE studio_jobs DROP CONSTRAINT studio_jobs_status_check;
ALTER TABLE studio_jobs ADD CONSTRAINT studio_jobs_status_check
    CHECK (status IN ('queued', 'running', 'done', 'failed', 'paste'));

-- The third assistant: the teacher's own chat in the browser (no key stored).
ALTER TABLE ai_settings DROP CONSTRAINT ai_settings_provider_check;
ALTER TABLE ai_settings ADD CONSTRAINT ai_settings_provider_check
    CHECK (provider IN ('local', 'anthropic', 'openai', 'chat'));
