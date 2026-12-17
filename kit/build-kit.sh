#!/bin/bash
# Builds the laptop demo kit zip for Google Drive (Phase 15). Run on the dev host (ARM64 MS-R1):
#   kit/build-kit.sh            -> materials/Planer-demo-laptop-<date>.zip (Mac, Windows, Linux)
#   kit/build-kit.sh macos      -> materials/Planer-demo-macOS-<date>.zip (Apple M-series only, Phase 16)
# 2026-11-11 (user: "name them with current date, so we know from which version it is"): the zip
# carries the build date (Athens), and only the latest zip of each kind is kept in materials/.
# Images for both chip types (Apple M-series = arm64, Intel/AMD Windows laptops = amd64) come from
# one source snapshot - do not edit the code while this runs. The demo licence (school id + code)
# comes from .secrets/kit.env (gitignored); DB and demo passwords are generated per kit build.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
source .secrets/kit.env
PUB=$(grep '^PORTAL_LICENCE_PUBKEYS=' deploy/.env | cut -d= -f2-)
BUILD="kit-$(grep '^APP_BUILD=' deploy/.env | cut -d= -f2)"
TARGET="${1:-all}"
DIST="$ROOT/build/kit/Planer-demo"
ARCHES="arm64 amd64"
KIND=laptop
if [ "$TARGET" = macos ]; then
  ARCHES="arm64"
  KIND=macOS
fi
ZIP="$ROOT/materials/Planer-demo-$KIND-$(TZ=Europe/Athens date +%F).zip"
NATIVE=$(docker info --format '{{.Architecture}}' | sed 's/aarch64/arm64/; s/x86_64/amd64/')
rm -rf "$DIST" && mkdir -p "$DIST/images" "$DIST/demo" "$DIST/initdb"

for arch in $ARCHES; do
  echo "== images for $arch"
  for target in portal gateway; do
    docker build -q --platform "linux/$arch" -f deploy/Dockerfile --target "$target" -t "planer-$target:kit-$arch" . >/dev/null
  done
  docker tag "planer-portal:kit-$arch" planer-portal:kit
  docker tag "planer-gateway:kit-$arch" planer-gateway:kit
  docker save planer-portal:kit planer-gateway:kit -o "$DIST/images/planer-$arch.tar"
  docker image inspect planer-portal:kit --format '{{.Id}}' > "$DIST/images/planer-$arch.id"
done
# Leave this machine's own chip type tagged as :kit (for testing the kit here).
docker tag "planer-portal:kit-$NATIVE" planer-portal:kit
docker tag "planer-gateway:kit-$NATIVE" planer-gateway:kit

cp kit/compose.yml kit/compose.gpu.yml kit/compose.cloud.yml "$DIST/"
cp -r kit/bin "$DIST/"
if [ "$TARGET" = macos ]; then
  cp kit/*.command "$DIST/"
  cp "kit/CZYTAJ MNIE - Mac.txt" "$DIST/CZYTAJ MNIE.txt"
  rm -f "$DIST/bin/kit.ps1"
else
  cp kit/*.command kit/*.bat kit/start-planer.sh kit/start-planer-klasa.sh kit/stop-planer.sh kit/zmien-asystenta-ai.sh "kit/CZYTAJ MNIE.txt" "$DIST/"
fi
cp deploy/initdb/* "$DIST/initdb/"
cp data/demo/polski-4a-liceum.json "$DIST/demo/"
# 2026-11-10 (the pilot teacher): the official podstawa of technik reklamy for class 2HR; Phase 25
# (2026-12-11): every official document in data/podstawa/, imported by bin/setup.sh on each start.
mkdir -p "$DIST/demo/podstawa"
cp data/podstawa/*.json "$DIST/demo/podstawa/"
[ -f kit/Instrukcja.pdf ] && cp kit/Instrukcja.pdf "$DIST/"

# Letters and digits only (a leading "-" was once read as a command-line option by portalctl).
pw() { python3 -c 'import secrets, string; a = string.ascii_letters + string.digits; print("".join(secrets.choice(a) for _ in range(16)))'; }
TPW=$(pw); APW=$(pw)
umask 077
cat > "$DIST/.env" <<ENV
# Planer nauczyciela - laptop demo kit settings (generated $(TZ=Europe/Athens date '+%Y-%m-%d %H:%M') Athens).
# Demo only: fictional data, the portal listens on this computer only (127.0.0.1).
APP_BUILD=$BUILD
DB_OWNER_PASSWORD=$(pw)
DB_APP_PASSWORD=$(pw)
PORTAL_LICENCE_PUBKEYS=$PUB
KIT_SCHOOL_ID=$KIT_SCHOOL_ID
KIT_LICENCE_CODE=$KIT_LICENCE_CODE
KIT_TEACHER_PASSWORD=$TPW
KIT_ADMIN_PASSWORD=$APW
PORTAL_DEMO_ACCOUNTS=Nauczyciel języka polskiego (klasa 4A)|polski@demo.pl|$TPW;Administrator szkoły (dyrekcja, informatyk - ustawienia szkoły)|admin@demo.pl|$APW
KIT_MODEL=auto
ENV
umask 022
python3 - "$DIST" "$ZIP" <<'PY'
# Zip with Unix permissions kept (macOS Archive Utility restores them: .command files stay runnable).
import os, sys, zipfile
dist, out = sys.argv[1], sys.argv[2]
base = os.path.dirname(dist)
if os.path.exists(out):
    os.remove(out)
with zipfile.ZipFile(out, 'w', zipfile.ZIP_DEFLATED, allowZip64=True) as z:
    for root, dirs, files in os.walk(dist):
        dirs.sort()
        for f in sorted(files):
            p = os.path.join(root, f)
            info = zipfile.ZipInfo.from_file(p, os.path.relpath(p, base))
            info.external_attr = (os.stat(p).st_mode & 0xFFFF) << 16
            info.compress_type = zipfile.ZIP_DEFLATED
            with open(p, 'rb') as fh:
                z.writestr(info, fh.read())
print('zip:', out, round(os.path.getsize(out) / 1e6), 'MB')
PY
# Only the latest zip of this kind stays (older dates and the undated name used before 2026-11-11).
for old in "$ROOT"/materials/Planer-demo-"$KIND".zip "$ROOT"/materials/Planer-demo-"$KIND"-*.zip; do
  if [ -e "$old" ] && [ "$old" != "$ZIP" ]; then rm -f "$old" && echo "removed older: $(basename "$old")"; fi
done
