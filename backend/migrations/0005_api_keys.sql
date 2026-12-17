-- Phase 06: per-school API keys for the read-only public API (school systems pull data).
CREATE TABLE api_keys (
    id            uuid PRIMARY KEY,
    school_id     uuid NOT NULL REFERENCES schools(id),
    name          text NOT NULL,
    prefix        text NOT NULL,
    key_hash      bytea NOT NULL UNIQUE,
    created_by    uuid REFERENCES users(id),
    created_at    timestamptz NOT NULL DEFAULT now(),
    last_used_at  timestamptz,
    revoked_at    timestamptz
);
CREATE INDEX api_keys_school_idx ON api_keys(school_id);
ALTER TABLE api_keys ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant ON api_keys USING (app_bypass() OR school_id = app_school());
