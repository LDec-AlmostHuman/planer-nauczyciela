-- Phase 21 (2026-12-10, the user: "Connector for OpenAI, Claude ... Each teacher or school provides
-- the API key"): the AI assistant a school or a teacher uses. A school row (user_id NULL) is the
-- default; a teacher's own row wins over it. `local` = Bielik on this computer / the gateway's own
-- provider. The key is stored encrypted (AES-256-GCM, secret AI_KEY_SECRET) and never shown again -
-- only its last characters (`key_hint`).
CREATE TABLE ai_settings (
    id           uuid PRIMARY KEY,
    school_id    uuid NOT NULL REFERENCES schools(id),
    user_id      uuid REFERENCES users(id) ON DELETE CASCADE,
    provider     text NOT NULL CHECK (provider IN ('local', 'anthropic', 'openai')),
    model        text NOT NULL DEFAULT '',
    api_key_enc  bytea,
    key_hint     text NOT NULL DEFAULT '',
    updated_at   timestamptz NOT NULL DEFAULT now()
);
CREATE UNIQUE INDEX ai_settings_school_idx ON ai_settings(school_id) WHERE user_id IS NULL;
CREATE UNIQUE INDEX ai_settings_user_idx ON ai_settings(user_id) WHERE user_id IS NOT NULL;
ALTER TABLE ai_settings ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant ON ai_settings USING (app_bypass() OR school_id = app_school());

-- When the provider's limit or credit runs out the job waits (`not_before`) instead of failing,
-- and the teacher is told why (`paused`: rate_limit | quota).
ALTER TABLE studio_jobs ADD COLUMN not_before timestamptz;
ALTER TABLE studio_jobs ADD COLUMN paused text;
ALTER TABLE generation_jobs ADD COLUMN not_before timestamptz;
ALTER TABLE generation_jobs ADD COLUMN paused text;
