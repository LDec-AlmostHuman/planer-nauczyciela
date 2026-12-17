#!/bin/sh
# Database backup: pg_dump (custom format) from the db container into deploy/backups/,
# keeping the newest $KEEP files. Run from cron on the host, e.g. daily at 02:30:
#   30 2 * * * /path/to/deploy/backup.sh
# Restore (into an empty database):
#   docker exec -i planer-db pg_restore -U portal_owner -d portal --clean --if-exists < backups/<file>.dump
set -eu
cd "$(dirname "$0")"
KEEP="${KEEP:-14}"
mkdir -p backups
STAMP="$(date -u +%Y%m%dT%H%M%SZ)"
FILE="backups/portal-$STAMP.dump"
docker exec planer-db pg_dump -U portal_owner -d portal --format=custom > "$FILE.tmp"
mv "$FILE.tmp" "$FILE"
ls -1t backups/portal-*.dump | tail -n +"$((KEEP + 1))" | xargs -r rm -f
echo "backup written: $FILE"
