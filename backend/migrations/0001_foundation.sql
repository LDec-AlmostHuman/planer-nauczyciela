-- Phase 01 foundation: tenants, users, sessions, licences, audit log, system state.
-- Tenant tables carry school_id and are protected by row-level security as a backstop:
-- the app sets app.school_id per transaction; system tasks (login, session lookup) set app.bypass.

CREATE TABLE schools (
    id          uuid PRIMARY KEY,
    name        text NOT NULL,
    created_at  timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE users (
    id                    uuid PRIMARY KEY,
    school_id             uuid REFERENCES schools(id),
    email                 text NOT NULL UNIQUE,
    full_name             text NOT NULL,
    role                  text NOT NULL CHECK (role IN ('super_admin', 'school_admin', 'teacher')),
    password_hash         text NOT NULL,
    must_change_password  boolean NOT NULL DEFAULT false,
    active                boolean NOT NULL DEFAULT true,
    created_at            timestamptz NOT NULL DEFAULT now(),
    CHECK ((role = 'super_admin') = (school_id IS NULL))
);
CREATE INDEX users_school_idx ON users(school_id);

CREATE TABLE sessions (
    token_hash  bytea PRIMARY KEY,
    user_id     uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    created_at  timestamptz NOT NULL DEFAULT now(),
    expires_at  timestamptz NOT NULL
);
CREATE INDEX sessions_user_idx ON sessions(user_id);

CREATE TABLE licences (
    id            uuid PRIMARY KEY,
    school_id     uuid NOT NULL REFERENCES schools(id),
    kind          text NOT NULL,
    valid_from    date NOT NULL,
    valid_to      date NOT NULL,
    max_teachers  integer NOT NULL DEFAULT 0,
    code          text NOT NULL,
    installed_at  timestamptz NOT NULL DEFAULT now(),
    installed_by  uuid REFERENCES users(id)
);
CREATE INDEX licences_school_idx ON licences(school_id);

CREATE TABLE audit_log (
    id         bigserial PRIMARY KEY,
    school_id  uuid REFERENCES schools(id),
    user_id    uuid REFERENCES users(id),
    action     text NOT NULL,
    detail     jsonb NOT NULL DEFAULT '{}',
    at         timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX audit_school_idx ON audit_log(school_id, at);

-- Installation-wide key/value state (e.g. licence clock guard).
CREATE TABLE system_state (
    key    text PRIMARY KEY,
    value  text NOT NULL
);

-- Row-level security.
CREATE FUNCTION app_bypass() RETURNS boolean LANGUAGE sql STABLE AS
$$ SELECT coalesce(current_setting('app.bypass', true), '') = 'on' $$;
CREATE FUNCTION app_school() RETURNS uuid LANGUAGE sql STABLE AS
$$ SELECT nullif(current_setting('app.school_id', true), '')::uuid $$;

ALTER TABLE users ENABLE ROW LEVEL SECURITY;
ALTER TABLE licences ENABLE ROW LEVEL SECURITY;
ALTER TABLE audit_log ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant ON users USING (app_bypass() OR school_id = app_school());
CREATE POLICY tenant ON licences USING (app_bypass() OR school_id = app_school());
CREATE POLICY tenant ON audit_log USING (app_bypass() OR school_id = app_school());

GRANT SELECT, INSERT, UPDATE, DELETE ON ALL TABLES IN SCHEMA public TO portal_app;
GRANT USAGE, SELECT ON ALL SEQUENCES IN SCHEMA public TO portal_app;
ALTER DEFAULT PRIVILEGES IN SCHEMA public GRANT SELECT, INSERT, UPDATE, DELETE ON TABLES TO portal_app;
ALTER DEFAULT PRIVILEGES IN SCHEMA public GRANT USAGE, SELECT ON SEQUENCES TO portal_app;
