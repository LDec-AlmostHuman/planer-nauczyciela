#!/bin/sh
# Application role without table ownership, so Postgres row-level security applies to it.
# Migrations run as the owner role (POSTGRES_USER); the app connects as portal_app.
set -e
psql -v ON_ERROR_STOP=1 -U "$POSTGRES_USER" -d "$POSTGRES_DB" <<SQL
DO \$\$
BEGIN
  IF NOT EXISTS (SELECT FROM pg_roles WHERE rolname = 'portal_app') THEN
    CREATE ROLE portal_app LOGIN PASSWORD '${PORTAL_APP_PASSWORD}';
  END IF;
END \$\$;
GRANT CONNECT ON DATABASE "$POSTGRES_DB" TO portal_app;
SQL
