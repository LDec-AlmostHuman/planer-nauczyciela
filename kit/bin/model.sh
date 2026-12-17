#!/bin/sh
# Laptop kit: start llama.cpp with the selected Bielik once its file is complete (Phase 15).
# q8_0 KV cache with flash attention halves the context memory; one slot (one teacher).
# No --jinja: with Bielik's template it builds a broken JSON grammar ("Failed to initialize
# samplers", llama.cpp b12124); the built-in ChatML handling matches Bielik's template.
set -eu
while :; do
  f=$(cat /models/selected 2>/dev/null || true)
  if [ -n "$f" ] && [ -f "/models/$f" ]; then break; fi
  sleep 5
done
# Threads: about two thirds of the CPUs. Laptops and the MS-R1 mix fast and slow cores; using all
# of them made Bielik 11B twice as slow on the MS-R1 (12 CPUs: 2.6 tok/s, 8 threads: 5.2 tok/s).
threads="${MODEL_THREADS:-auto}"
if [ "$threads" = auto ]; then
  n=$(nproc)
  threads=$((n - n / 3))
fi
echo "starting llama-server with $f, $threads threads"
exec /app/llama-server -m "/models/$f" --host 0.0.0.0 --port 8080 \
  -c "${MODEL_CTX:-16384}" -t "$threads" -np 1 -fa on -ctk q8_0 -ctv q8_0
