#!/bin/bash
# Planer nauczyciela - laptop kit, macOS and Linux (Phase 15). Called by "Start Planer" and
# "Stop Planer"; Windows uses kit.ps1 with the same steps. Messages are in Polish for the teacher.
#   kit.sh start   start Docker if needed, load our images, start everything, open the browser
#   kit.sh stop    stop everything (data stays) and close Docker Desktop
#   kit.sh choose  ask again which AI assistant to use, then start ("Zmień asystenta AI")
#   kit.sh class   start for a lesson with pupils ("Start Planer - lekcja z uczniami"): the pupils'
#                  pages also on the laptop's address in the school's Wi-Fi (Phase 23 Stage 1)
#
# 2026-11-12 (the pilot teacher's first start on his Mac; user: "we should have messages inside showing in
# terminal saying 'To zajmie około 20 minut w zależności od szybkości internetu' ... as the pilot teacher is
# completely not technical"): numbered steps with the usual time of each, a running clock while
# waiting, the model download as "Pobrano 2,3 z 6,7 GB (34%) - zostało ok. 12 min" (on a laptop
# it runs in the background after the start, so the window used to say "Planer działa" while 5-7 GB
# were still coming), technical output in planer-start.log, and a second start while one is
# running only says so (the pilot teacher double-clicked twice: two windows pulled the same model).
set -u
cd "$(dirname "$0")/.." || exit 1
PORT="${KIT_PORT:-5190}"
HOST="${KIT_BIND:-127.0.0.1}"
URL="http://${HOST}:${PORT}"
LOG="$PWD/planer-start.log"
say() { printf '\n==> %s\n' "$*"; }
note() { printf '    %s\n' "$*"; }
fail() {
  stop_awake
  printf '\n!!! %s\n' "$*"
  note "Szczegóły dla pomocy technicznej: plik planer-start.log w folderze Planera."
  exit 1
}
# Technical output goes to the log, not to the teacher's window.
quiet() { "$@" >>"$LOG" 2>&1; }

docker_up() { docker info >/dev/null 2>&1; }

# Mac: no automatic sleep while Planer runs (user 2026-11-12, after the installation manual's power
# settings: "Please implement it"). macOS's own caffeinate from Start until Stop Planer, so also
# while lessons are written from the browser after this window is closed. Idle sleep only: the
# screen may turn off, and closing the lid still puts the Mac to sleep.
AWAKE="$PWD/.planer-awake.pid"
stop_awake() {
  local pid
  [ -f "$AWAKE" ] || return 0
  pid=$(cat "$AWAKE" 2>/dev/null)
  # Only our own caffeinate (a stale number may belong to another process by now).
  if [ -n "$pid" ] && ps -p "$pid" -o comm= 2>/dev/null | grep -q caffeinate; then kill "$pid" 2>/dev/null; fi
  rm -f "$AWAKE"
}
stay_awake() {
  [ "$(uname)" = Darwin ] || return 0
  command -v caffeinate >/dev/null 2>&1 || return 0
  stop_awake
  nohup caffeinate -is >/dev/null 2>&1 &
  echo $! >"$AWAKE"
}

# Phase 23 Stage 1 (the kit in a classroom): the laptop's address in the school's network - the
# interface of the default route, and only a private address (a laptop on a public address would
# otherwise put the pupils' pages on the internet).
lan_ip() {
  local ip="" ifc
  if [ "$(uname)" = Darwin ]; then
    ifc=$(route -n get default 2>/dev/null | awk '/interface:/{print $2}')
    [ -n "$ifc" ] && ip=$(ipconfig getifaddr "$ifc" 2>/dev/null)
  else
    ip=$(ip -4 route get 1.1.1.1 2>/dev/null | awk '{for (i = 1; i < NF; i++) if ($i == "src") print $(i + 1)}')
  fi
  case "$ip" in
    10.* | 192.168.* | 172.1[6-9].* | 172.2[0-9].* | 172.3[01].*) printf '%s' "$ip" ;;
    *) return 1 ;;
  esac
}
CLASS_URL=""

# Minutes as the teacher reads them.
mins() {
  local s=$1
  if [ "$s" -lt 60 ]; then printf 'niecała minuta'
  elif [ "$s" -lt 3600 ]; then printf '%d min' $(((s + 30) / 60))
  else printf '%d godz. %d min' $((s / 3600)) $(((s % 3600) / 60)); fi
}
# Bytes as gigabytes with a Polish decimal comma.
gb() { awk -v b="$1" 'BEGIN { printf "%.1f", b / 1e9 }' | tr . ,; }

# Wait until the check passes, showing how long it takes on one line. $1 = limit in seconds.
wait_for() {
  local limit=$1 start=$SECONDS t
  shift
  while ! "$@" >/dev/null 2>&1; do
    t=$((SECONDS - start))
    if [ "$t" -ge "$limit" ]; then printf '\n'; return 1; fi
    printf '\r    czekam… %d:%02d ' $((t / 60)) $((t % 60))
    sleep 2
  done
  t=$((SECONDS - start))
  [ "$t" -gt 0 ] && printf '\r    gotowe po %d:%02d      \n' $((t / 60)) $((t % 60))
  return 0
}

# One start at a time: a second double-click only says that Planer is already starting.
LOCK="${TMPDIR:-/tmp}/planer-kit-start.lock"
take_lock() {
  if ! mkdir "$LOCK" 2>/dev/null; then
    if kill -0 "$(cat "$LOCK/pid" 2>/dev/null)" 2>/dev/null; then
      say "Planer uruchamia się już w innym oknie Terminala."
      note "Poczekaj na tamto okno - to możesz zamknąć."
      exit 0
    fi
    rm -rf "$LOCK" && mkdir "$LOCK"
  fi
  echo $$ >"$LOCK/pid"
  trap 'rm -rf "$LOCK"' EXIT
}

start_docker() {
  say "Krok 1 z 4: Docker Desktop"
  if docker_up; then note "Docker Desktop działa."; return 0; fi
  note "Uruchamiam Docker Desktop - zwykle do 2 minut."
  docker desktop start >/dev/null 2>&1 || { [ "$(uname)" = Darwin ] && open -a Docker; } || true
  wait_for 180 docker_up && return 0
  fail "Docker nie odpowiada. Uruchom Docker Desktop ręcznie (ikona wieloryba) i kliknij Start Planer jeszcze raz."
}

load_images() {
  say "Krok 2 z 4: Planer na tym komputerze"
  case "$(docker info --format '{{.Architecture}}')" in
    aarch64|arm64) arch=arm64 ;;
    x86_64|amd64) arch=amd64 ;;
    *) fail "Nieobsługiwany procesor: $(docker info --format '{{.Architecture}}')" ;;
  esac
  want=$(cat "images/planer-${arch}.id" 2>/dev/null)
  have=$(docker image inspect planer-portal:kit --format '{{.Id}}' 2>/dev/null)
  if [ -n "$want" ] && [ "$want" = "$have" ]; then note "Planer jest już przygotowany."; return 0; fi
  note "Przygotowuję Planer (tylko przy pierwszym uruchomieniu tej wersji) - około 1-2 minut."
  quiet docker load -i "images/planer-${arch}.tar" || fail "Nie udało się przygotować Planera."
  note "Gotowe."
}

portal_up() { curl -fsS --max-time 3 "${URL}/api/version"; }

# Mac: Docker Model Runner runs Bielik on the Mac itself with the GPU (user 2026-11-09: "We should
# use GPU on macOS"). Turned on when off; the CPU container only as a last resort, with a warning.
# KIT_GPU=off forces the container. Model sized by the RAM (16 GB M4: Bielik 11B).
runner_up() { docker model status; }
use_gpu() {
  [ "$(uname)" = Darwin ] && [ "${KIT_GPU:-auto}" != off ] || return 1
  runner_up >/dev/null 2>&1 && return 0
  note "Włączam asystenta AI na karcie graficznej Maca (Docker Model Runner) - do pół minuty."
  docker desktop enable model-runner >/dev/null 2>&1
  wait_for 30 runner_up && return 0
  note "UWAGA: asystent AI zadziała wolniej, na procesorze (Docker Model Runner jest niedostępny)."
  note "Zaktualizuj Docker Desktop i włącz: Ustawienia -> AI -> Enable Docker Model Runner."
  return 1
}

# 2026-12-14 (final check of 059): 8k was too small for a whole lesson pack - the request for the
# note took 5.8k tokens and Bielik's answer was cut at 8,191 three times out of three. 16k with
# the context memory in q8_0 (as in model.sh) takes 8.4 GB of GPU memory, what 8k took without it,
# so it still fits a 16 GB Mac. The flags are tried with one short question: where Model Runner
# or the model does not take them, the former 8k stays.
gpu_context() {
  local pid left=180
  if quiet docker model configure --context-size "${KIT_GPU_CTX:-16384}" "$KIT_DMR_MODEL" -- \
    --flash-attn on --cache-type-k q8_0 --cache-type-v q8_0; then
    note "Wczytuję asystenta AI do pamięci - do 3 minut."
    docker model run "$KIT_DMR_MODEL" "Odpowiedz jednym słowem: tak" </dev/null >>"$LOG" 2>&1 &
    pid=$!
    while kill -0 "$pid" 2>/dev/null && [ "$left" -gt 0 ]; do
      sleep 1
      left=$((left - 1))
    done
    # Still loading after 3 minutes is a slow computer, not a refusal: the setting stays.
    if kill -0 "$pid" 2>/dev/null; then
      kill "$pid" 2>/dev/null
      return 0
    fi
    wait "$pid" && return 0
  fi
  echo "gpu_context: 16k with q8_0 not accepted, back to 8k" >>"$LOG"
  quiet docker model configure --context-size 8192 "$KIT_DMR_MODEL" || true
}

gpu_model() {
  local mem
  mem=$(sysctl -n hw.memsize 2>/dev/null || echo 0)
  if [ "${KIT_MODEL:-auto}" = 7b ] || { [ "${KIT_MODEL:-auto}" = auto ] && [ "$mem" -lt 15000000000 ]; }; then
    echo "hf.co/speakleash/bielik-minitron-7b-v3.0-instruct-gguf:Q4_K_M"
  else
    echo "hf.co/speakleash/bielik-11b-v3.0-instruct-gguf:Q4_K_M"
  fi
}

# Phase 21 (2026-12-10, the user: "choosing of the provider when we launch the app, so user doesn't
# have to download models that are not required"): Bielik on this computer, or Claude / ChatGPT
# over the internet with an own API key. Asked once; kept outside the kit folder (~/.planer), like
# the secret the API keys are encrypted with - a newer kit unzipped elsewhere keeps both, so the
# stored keys stay readable. "Zmień asystenta AI" asks again.
PLANER_HOME="$HOME/.planer"
CHOICE="$PLANER_HOME/asystent"
SECRET="$PLANER_HOME/ai-key-secret"
ai_mode() { cat "$CHOICE" 2>/dev/null; }
ensure_secret() {
  mkdir -p "$PLANER_HOME"
  if [ ! -s "$SECRET" ]; then
    (umask 077 && head -c 32 /dev/urandom | base64 >"$SECRET")
  fi
  AI_KEY_SECRET=$(cat "$SECRET")
  export AI_KEY_SECRET
}
# Bielik already here: in Docker Model Runner (Mac) or in the kit's model volume.
bielik_here() {
  docker model ls 2>/dev/null | grep -qi bielik && return 0
  docker volume inspect planer_models >/dev/null 2>&1
}
choose() {
  local here="" answer
  bielik_here && here=" (Bielik jest już na tym komputerze)"
  say "Wybierz asystenta AI, który będzie pisał lekcje (pytam tylko raz)"
  note "1 = Bielik na tym komputerze${here}"
  note "    Działa bez internetu i bez opłat. Za pierwszym razem pobiera ok. 5-7 GB"
  note "    (około 20 minut). Potrzebuje mocnego komputera (najlepiej 16 GB pamięci)."
  note "2 = Claude lub ChatGPT przez internet"
  note "    Nic nie pobiera i pisze szybciej. Potrzebny klucz API z konta Anthropic"
  note "    lub OpenAI. Klucz API to NIE subskrypcja Claude Pro ani ChatGPT Plus -"
  note "    zakłada się go osobno i płaci za niego osobno, u dostawcy."
  note "    Klucz wpiszesz po uruchomieniu, w Planerze: Asystent AI."
  # Phase 22 (the pilot teacher's prototype: "Kopiuj polecenie → Otwórz ChatGPT → Wklej wynik").
  note "3 = ChatGPT lub Claude w przeglądarce, na Twoim koncie"
  note "    Nic nie pobiera i nie potrzebuje klucza API - wystarczy zwykłe konto"
  note "    (także Plus lub Pro). Planer daje polecenie do skopiowania, Ty wklejasz"
  note "    odpowiedź czatu z powrotem."
  note "Zmienisz to później plikiem „Zmień asystenta AI” w folderze Planera."
  while :; do
    printf '
    Wpisz 1, 2 lub 3 i naciśnij Enter: '
    read -r answer </dev/tty || answer=1
    case "$answer" in
      1) echo local >"$CHOICE"; note "Wybrano: Bielik na tym komputerze."; return 0 ;;
      2) echo cloud >"$CHOICE"; note "Wybrano: Claude lub ChatGPT przez internet."; return 0 ;;
      3) echo chat >"$CHOICE"; note "Wybrano: ChatGPT lub Claude w przeglądarce."; return 0 ;;
    esac
  done
}

# The database first, with this kit's passwords (bin/db-passwords.sh): a newer kit unzipped next to
# an older one starts on the same data, whose roles still have the older kit's passwords.
db_ready() { "${COMPOSE[@]}" exec -T db pg_isready -U portal_owner -d portal; }
start_db() {
  quiet "${COMPOSE[@]}" up -d db || return 1
  wait_for 120 db_ready || return 1
  quiet "${COMPOSE[@]}" exec -T db sh /kit/db-passwords.sh
}

compose_up() {
  COMPOSE=(docker compose)
  say "Krok 3 z 4: Asystent AI"
  ensure_secret
  [ -n "$(ai_mode)" ] || choose
  KIT_AI=$(ai_mode)
  export KIT_AI
  # Phase 22: the teacher's own chat needs no model either (compose.cloud.yml: Bielik not started).
  if [ "$KIT_AI" = cloud ] || [ "$KIT_AI" = chat ]; then
    if [ "$KIT_AI" = chat ]; then
      note "Asystent AI: ChatGPT lub Claude w przeglądarce - nic nie trzeba pobierać."
    else
      note "Asystent AI: Claude lub ChatGPT przez internet - nic nie trzeba pobierać."
    fi
    COMPOSE=(docker compose -f compose.yml -f compose.cloud.yml)
    say "Krok 4 z 4: Uruchamiam Planer"
    note "Za pierwszym razem pobieram jeszcze bazę danych - kilka minut."
    start_db || return 1
    quiet "${COMPOSE[@]}" up -d
    # Switched from Bielik: its containers (CPU) are stopped; their volume stays for a return.
    COMPOSE_PROFILES=local quiet docker compose stop fetch model || true
    return 0
  fi
  note "Asystent AI: Bielik na tym komputerze."
  # Bielik's services (llama.cpp on the CPU) are in the `local` profile.
  export COMPOSE_PROFILES=local
  if use_gpu; then
    KIT_DMR_MODEL=$(gpu_model)
    export KIT_DMR_MODEL
    # Pull only once - later starts must work without internet.
    if docker model inspect "$KIT_DMR_MODEL" >/dev/null 2>&1; then
      note "Asystent AI jest już na tym komputerze."
    else
      note "Pobieram asystenta AI Bielik (ok. 5-7 GB, tylko za pierwszym razem)."
      note "To zajmie około 20 minut - w zależności od szybkości internetu"
      note "(przy wolniejszym internecie nawet godzinę). Poniżej widać postęp pobierania."
      note "Nie zamykaj tego okna i nie usypiaj komputera."
      echo
      # 2026-11-12 (the pilot teacher's Mac): the pull broke at 1.8 of 6.7 GB ("write file: unexpected EOF") -
      # two windows were pulling at once, but a dropped connection does the same. Three tries.
      local try
      for try in 1 2 3; do
        docker model pull "$KIT_DMR_MODEL" && break
        [ "$try" -eq 3 ] && fail "Nie udało się pobrać asystenta AI. Sprawdź internet i kliknij Start Planer jeszcze raz."
        note "Pobieranie przerwało się - próbuję ponownie za 15 sekund (próba $((try + 1)) z 3)."
        sleep 15
      done
      note "Asystent AI pobrany."
    fi
    gpu_context
    COMPOSE=(docker compose -f compose.yml -f compose.gpu.yml)
    say "Krok 4 z 4: Uruchamiam Planer"
    note "Za pierwszym razem pobieram jeszcze bazę danych - kilka minut."
    start_db || return 1
    quiet "${COMPOSE[@]}" up -d
  else
    note "Asystent AI pobierze się po uruchomieniu Planera (krok 4) - postęp zobaczysz tutaj."
    say "Krok 4 z 4: Uruchamiam Planer"
    note "Za pierwszym razem pobieram jeszcze bazę danych - kilka minut."
    start_db || return 1
    quiet "${COMPOSE[@]}" up -d
  fi
}

# The model behind Planer: its download (laptop kit, in the background) and loading, from the
# public status the lights use. Ends when the model answers, or after 15 min without a download.
status_json() { curl -fsS --max-time 5 "${URL}/api/meta/status" 2>/dev/null; }
json_num() { sed -n "s/.*\"$1\":\([0-9][0-9]*\).*/\1/p"; }
json_str() { sed -n "s/.*\"$1\":\"\([a-z_]*\)\".*/\1/p"; }
wait_model() {
  local shown="" d0=0 t0=0 since=$SECONDS s model done_b total el got eta t left
  # Phase 21: Claude / ChatGPT - no model to wait for; the key is entered in Planer.
  # Phase 22: nor for the teacher's own chat.
  [ "${KIT_AI:-local}" = cloud ] && return 0
  [ "${KIT_AI:-local}" = chat ] && return 0
  while :; do
    s=$(status_json)
    model=$(printf '%s' "$s" | json_str model)
    if [ "$model" = ready ] || [ "$model" = remote ]; then break; fi
    done_b=$(printf '%s' "$s" | json_num "done")
    total=$(printf '%s' "$s" | json_num total)
    if [ -n "$total" ] && [ "${total:-0}" -gt 0 ] && [ -n "$done_b" ]; then
      if [ "$shown" != download ]; then
        say "Pobieram asystenta AI Bielik (ok. $(gb "$total") GB, tylko za pierwszym razem)."
        note "To zajmie około 20 minut - w zależności od szybkości internetu"
        note "(przy wolniejszym internecie nawet godzinę)."
        note "Planer możesz już oglądać w przeglądarce. Pisanie lekcji zadziała po pobraniu."
        note "Nie usypiaj komputera. To okno możesz zamknąć - pobieranie i tak trwa dalej."
        shown=download d0=$done_b t0=$SECONDS
      fi
      eta=""
      el=$((SECONDS - t0)) got=$((done_b - d0))
      if [ "$el" -ge 20 ] && [ "$got" -gt 0 ]; then
        left=$(((total - done_b) * el / got))
        if [ "$left" -lt 60 ]; then eta=" - już prawie koniec"; else eta=" - zostało ok. $(mins "$left")"; fi
      fi
      printf '\r    Pobrano %s z %s GB (%d%%)%s        ' "$(gb "$done_b")" "$(gb "$total")" $((done_b * 100 / total)) "$eta"
      since=$SECONDS
    else
      if [ "$shown" != loading ]; then
        [ "$shown" = download ] && printf '\n'
        say "Wczytuję asystenta AI do pamięci - zwykle 1-3 minuty."
        shown=loading since=$SECONDS
      fi
      t=$((SECONDS - since))
      if [ "$t" -ge 900 ]; then
        printf '\n'
        note "To trwa dłużej niż zwykle. Sprawdź światełka w prawym górnym rogu Planera."
        return 0
      fi
      printf '\r    czekam… %d:%02d ' $((t / 60)) $((t % 60))
    fi
    sleep 3
  done
  [ -n "$shown" ] && printf '\n'
  note "Asystent AI jest gotowy."
}

open_browser() {
  if [ "$(uname)" = Darwin ]; then open "$URL"; else xdg-open "$URL" >/dev/null 2>&1 || true; fi
}

do_start() {
  printf '\n========================================================\n'
  printf ' PLANER NAUCZYCIELA - uruchamianie\n'
  printf ' Nie zamykaj tego okna, dopóki nie pojawi się napis GOTOWE.\n'
  printf '========================================================\n'
  command -v docker >/dev/null 2>&1 || fail "Brak programu Docker Desktop. Zainstaluj go według pliku CZYTAJ MNIE."
  take_lock
  stay_awake
  # Emptied only by the start that holds the lock (a second double-click must not wipe it).
  : >"$LOG"
  start_docker
  load_images
  compose_up || fail "Nie udało się uruchomić Planera."
  note "Czekam, aż Planer będzie gotowy - zwykle do minuty."
  wait_for 240 portal_up || fail "Planer nie odpowiada. Kliknij Stop Planer, a potem Start Planer jeszcze raz."
  # 2026-11-12: the demo accounts are made (or get this kit's passwords) a few seconds after the
  # portal answers - "Użyj" on the login page must not come before that.
  quiet "${COMPOSE[@]}" wait setup || true
  open_browser
  note "Planer otwiera się w przeglądarce."
  wait_model
  say "GOTOWE! Planer działa w przeglądarce: ${URL}"
  note "Jeśli przeglądarka się nie otworzyła, wpisz ten adres ręcznie."
  note "Światełka w prawym górnym rogu są zielone, gdy wszystko jest gotowe."
  if [ "$KIT_AI" = cloud ]; then
    note "Klucz API do Claude lub ChatGPT wpisz w Planerze: Asystent AI (u góry strony)."
  fi
  if [ "$KIT_AI" = chat ]; then
    note "Lekcje przygotujesz w swoim czacie: Planer da polecenie do skopiowania."
  fi
  if [ -n "$CLASS_URL" ]; then
    say "Lekcja z uczniami: uczniowie w tej samej sieci Wi-Fi wchodzą na ${CLASS_URL}"
    note "Kod klasy i kod QR są na stronie klasy w Planerze (Uczniowie: kod klasy)."
    note "Mac może zapytać, czy pozwolić Dockerowi na połączenia przychodzące - kliknij Pozwól."
    note "Po lekcji kliknij Stop Planer albo zwykły Start Planer - uczniowie nie będą już mieli dostępu."
  fi
  note "To okno możesz już zamknąć. Aby zatrzymać Planer, kliknij Stop Planer."
  if [ -f "$AWAKE" ]; then
    note "Mac nie zaśnie sam, dopóki Planer działa (do kliknięcia Stop Planer)."
    note "Zamknięcie pokrywy nadal usypia komputer - gdy pracuje asystent, nie zamykaj jej."
  fi
}

case "${1:-}" in
  start)
    do_start
    ;;
  choose)
    # "Zmień asystenta AI": the question again, then a start with the new choice (a running
    # Planer is updated in place - the data stays).
    mkdir -p "$PLANER_HOME"
    rm -f "$CHOICE"
    do_start
    ;;
  class)
    # Phase 23 Stage 1 ("Start Planer - lekcja z uczniami"): the pupils' port on the laptop's
    # address in the school's Wi-Fi, and that address in the pupils' links and QR codes. The
    # teacher's Planer stays on this computer; a normal start puts the pupils' port back on it.
    ip=$(lan_ip) || fail "Ten komputer nie jest w sieci szkolnej (Wi-Fi). Połącz się z siecią i spróbuj ponownie."
    export KIT_CLASS_BIND="$ip"
    export PUPIL_BASE_URL="http://${ip}:${KIT_CLASS_PORT:-5191}"
    CLASS_URL="${PUPIL_BASE_URL}/klasa"
    do_start
    ;;
  stop)
    stop_awake
    if docker_up; then
      # Phase 24 C (Phase 20 revision 2, item 14; the user, 2026-12-11): Stop keeps closing
      # Docker Desktop, but a pop-up says so first. It closes itself after a minute, so a Stop
      # with nobody at the screen still finishes. Linux (rehearsals) keeps the console lines.
      if [ "$(uname)" = Darwin ]; then
        osascript -e 'display dialog "Zatrzymuję Planer i zamykam Docker Desktop - Twoja praca jest zapisana." with title "Stop Planer" buttons {"OK"} default button "OK" with icon note giving up after 60' >/dev/null 2>&1 || true
      fi
      say "Zatrzymuję Planer - kilka sekund…"
      # Bielik's CPU containers are in the `local` profile - stopped too.
      COMPOSE_PROFILES=local quiet docker compose stop
      say "Zamykam Docker Desktop…"
      docker desktop stop >/dev/null 2>&1 || { [ "$(uname)" = Darwin ] && osascript -e 'quit app "Docker"'; } || true
    fi
    say "Planer zatrzymany. Twoja praca jest zapisana - możesz wyłączyć komputer."
    ;;
  *)
    echo "użycie: kit.sh start|stop|choose|class"
    exit 2
    ;;
esac
