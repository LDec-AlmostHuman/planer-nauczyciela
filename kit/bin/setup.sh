#!/bin/sh
# Laptop kit, first start only: demo school with class 4A (fictional data) and two demo accounts
# (Phase 15). Skipped when the demo school already exists, so the teacher's own work survives.
set -eu
# Official core curricula (data/podstawa/*.json): technik reklamy 333907 for class 2HR and, from
# Phase 25 (2026-12-11), the general-education subjects. On every start, also on older data - a
# newer kit brings new documents to the teacher's existing classes; an unchanged file is a no-op.
import_podstawa() {
  for f in /demo/podstawa/*.json; do
    # A document that does not load (e.g. a corrected text under an old version label) is
    # reported, never a reason for Planer not to start.
    portalctl import-podstawa --file="$f" || echo "podstawa $(basename "$f"): not loaded"
  done
}
if portalctl list-schools | grep -q "$KIT_SCHOOL_ID"; then
  # 2026-11-12: a newer kit on older data - the login page's demo accounts ("Użyj") show this
  # kit's passwords, so the two accounts get them (the teacher's work stays as it is).
  portalctl set-password --email=polski@demo.pl --password="$KIT_TEACHER_PASSWORD"
  portalctl set-password --email=admin@demo.pl --password="$KIT_ADMIN_PASSWORD"
  import_podstawa
  echo "demo already set up - demo account passwords match this kit"
  exit 0
fi
# Phase 25: the podstawa before the demo - class 4A follows the official polski text.
import_podstawa
# Values as --option=value: a value starting with "-" must not be read as an option (2026-11-09:
# a generated password "-w..." broke the first start).
portalctl seed-demo --code="$KIT_LICENCE_CODE" --teacher-email=polski@demo.pl \
  --teacher-password="$KIT_TEACHER_PASSWORD" < /demo/polski-4a-liceum.json
portalctl create-user --school-id="$KIT_SCHOOL_ID" --email=admin@demo.pl \
  --name="Administrator (demo)" --role=school_admin
portalctl set-password --email=admin@demo.pl --password="$KIT_ADMIN_PASSWORD"
echo "demo set up"
