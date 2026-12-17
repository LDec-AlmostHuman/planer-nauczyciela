#!/bin/sh
# Laptop kit: pick and download the Bielik model once (Phase 15). Runs in curlimages/curl.
# Memory is what Docker gives its machine (Docker Desktop on Mac/Windows: usually half the RAM):
# 11B needs about 9 GB with the context, so smaller machines get the 7B Minitron.
set -eu
cd /models
mem_kb=$(awk '/MemTotal/ {print $2}' /proc/meminfo)
choice="${KIT_MODEL:-auto}"
if [ "$choice" = auto ]; then
  if [ "$mem_kb" -ge 11500000 ]; then choice=11b; else choice=7b; fi
fi
case "$choice" in
  11b) repo=Bielik-11B-v3.0-Instruct-GGUF; file=Bielik-11B-v3.0-Instruct.Q4_K_M.gguf; bytes=6724051584 ;;
  7b) repo=Bielik-Minitron-7B-v3.0-Instruct-GGUF; file=minitron-Bielik-7B-v3.0-Instruct-GGUF.Q4_K_M.gguf; bytes=4501556256 ;;
  *) echo "KIT_MODEL must be auto, 11b or 7b"; exit 1 ;;
esac
echo "memory ${mem_kb} kB -> model ${choice} (${file})"
if [ -f "$file" ] && [ "$(stat -c %s "$file")" = "$bytes" ]; then
  echo "$file" > selected
  rm -f download.json
  echo "model ready"
  exit 0
fi
printf '{"file":"%s","bytes":%s}\n' "$file" "$bytes" > download.json
touch "$file.part"
# No internet yet? Keep trying - the status lights show the download waiting.
until curl -fsSL -C - --retry 3 --retry-delay 5 -o "$file.part" "https://huggingface.co/speakleash/$repo/resolve/main/$file"; do
  echo "download interrupted - retrying in 15 s"
  sleep 15
done
if [ "$(stat -c %s "$file.part")" != "$bytes" ]; then
  echo "unexpected size - starting the download again"
  rm -f "$file.part"
  exit 1
fi
mv "$file.part" "$file"
echo "$file" > selected
rm -f download.json
echo "model downloaded"
