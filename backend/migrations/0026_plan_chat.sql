-- Phase 22 (B5, the pilot teacher's prototype: the rozkład prepared in the teacher's own ChatGPT or Claude
-- chat): the year plan's jobs - the outline, the lessons of a dział, the fill of an imported
-- rozkład - wait for the chat as the studio's do (0023). A job in chat mode stops in the status
-- `paste` with the task the gateway would get (`chat_task`, scrubbed of personal data); the
-- teacher copies its prompt, pastes the chat's answer (`pasted`), and the job runs again through
-- the same pipeline checks. `chat_error` says why a pasted answer was not taken. `via_chat`: the
-- teacher chose the chat for this plan (otherwise only an assistant set to the chat sends there).
ALTER TABLE programmes ADD COLUMN via_chat boolean NOT NULL DEFAULT false;

ALTER TABLE generation_jobs ADD COLUMN chat_path text;
ALTER TABLE generation_jobs ADD COLUMN chat_task jsonb;
ALTER TABLE generation_jobs ADD COLUMN pasted text;
ALTER TABLE generation_jobs ADD COLUMN chat_error text;
ALTER TABLE generation_jobs DROP CONSTRAINT generation_jobs_status_check;
ALTER TABLE generation_jobs ADD CONSTRAINT generation_jobs_status_check
    CHECK (status IN ('queued', 'running', 'done', 'failed', 'paste'));
