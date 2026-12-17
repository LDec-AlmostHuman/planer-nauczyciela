#!/bin/sh
# Runs inside the database container at every kit start (kit.sh / kit.ps1:
# docker compose exec -T db sh /kit/db-passwords.sh).
# 2026-11-12 (installation manual, "update" chapter): every kit build generates new database
# passwords in its .env, but Postgres sets them only once, when the database is created
# (initdb/01-roles.sh). A newer kit unzipped next to an older one starts on the same data volume
# (project "planer"), so its portal could not log in to its own database. The roles get this
# kit's passwords on every start (the container has them from .env); local socket, no password.
set -eu
psql -q -v ON_ERROR_STOP=1 -U "$POSTGRES_USER" -d "$POSTGRES_DB" <<SQL
ALTER ROLE "$POSTGRES_USER" PASSWORD '$POSTGRES_PASSWORD';
ALTER ROLE portal_app PASSWORD '$PORTAL_APP_PASSWORD';
SQL
echo "database passwords match this kit"
