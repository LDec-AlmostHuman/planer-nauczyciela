# Planer nauczyciela - laptop kit, Windows (Phase 15). Called by "Start Planer.bat" and
# "Stop Planer.bat"; macOS/Linux use kit.sh with the same steps. Messages in Polish.
# 2026-11-12 (user, after the pilot teacher's first start: messages for a teacher who is not technical, e.g.
# "To zajmie około 20 minut w zależności od szybkości internetu"): numbered steps with the usual
# time, a running clock while waiting, the model download as "Pobrano 2,3 z 6,7 GB (34%) -
# zostało ok. 12 min" (it runs in the background after the start), technical output in
# planer-start.log, one start at a time. Same texts as kit.sh.
# Phase 21 (2026-12-10): `choose` asks again which AI assistant to use, then starts
# ("Zmien asystenta AI.bat").
# Phase 23 Stage 1 (2026-12-11): `class` starts for a lesson with pupils ("Start Planer - lekcja z
# uczniami.bat"): the pupils' pages also on the laptop's address in the school's Wi-Fi.
param([Parameter(Mandatory = $true)][ValidateSet('start', 'stop', 'choose', 'class')][string]$Action)
$ErrorActionPreference = 'Continue'
# 2026-11-12 (user: "Doesn't have to be with Polish letters. Latin is fine."): the messages are plain
# Latin (no a, e, l ...) - Polish letters in a Windows console depend on the PowerShell version and
# the font. The UTF-8 BOM and UTF-8 output stay (harmless). The Mac/Linux kit.sh keeps Polish
# letters: they showed correctly on the pilot teacher's Mac.
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
Set-Location (Split-Path -Parent $PSScriptRoot)
$Url = 'http://127.0.0.1:5190'
$Log = Join-Path (Get-Location) 'planer-start.log'
$Pl = [Globalization.CultureInfo]'pl-PL'

function Say($m) { Write-Host "`n==> $m" -ForegroundColor Green }
function Note($m) { Write-Host "    $m" }
function Fail($m) {
  Write-Host "`n!!! $m" -ForegroundColor Red
  Note 'Szczegoly dla pomocy technicznej: plik planer-start.log w folderze Planera.'
  Read-Host 'Nacisnij Enter, aby zamknac'
  exit 1
}
function DockerUp { docker info *> $null; return ($LASTEXITCODE -eq 0) }
function Gb($b) { return [string]::Format($Pl, '{0:N1}', $b / 1e9) }
function Mins($s) {
  if ($s -lt 3600) { return "$([math]::Round($s / 60)) min" }
  return "$([math]::Floor($s / 3600)) godz. $([math]::Floor(($s % 3600) / 60)) min"
}
function Clock($t) { return '{0}:{1:00}' -f [math]::Floor($t / 60), ($t % 60) }

# Wait until the check passes, showing how long it takes on one line.
function Wait-For($Limit, [scriptblock]$Check) {
  $sw = [Diagnostics.Stopwatch]::StartNew()
  while (-not (& $Check)) {
    $t = [int]$sw.Elapsed.TotalSeconds
    if ($t -ge $Limit) { Write-Host ''; return $false }
    Write-Host -NoNewline "`r    czekam... $(Clock $t) "
    Start-Sleep 2
  }
  $t = [int]$sw.Elapsed.TotalSeconds
  if ($t -gt 0) { Write-Host "`r    gotowe po $(Clock $t)      " }
  return $true
}

function Start-Docker {
  Say 'Krok 1 z 4: Docker Desktop'
  if (DockerUp) { Note 'Docker Desktop dziala.'; return }
  Note 'Uruchamiam Docker Desktop - zwykle do 2 minut.'
  docker desktop start *> $null
  if ($LASTEXITCODE -ne 0) {
    $exe = Join-Path $Env:ProgramFiles 'Docker\Docker\Docker Desktop.exe'
    if (Test-Path $exe) { Start-Process $exe }
  }
  if (Wait-For 180 { DockerUp }) { return }
  Fail 'Docker nie odpowiada. Uruchom Docker Desktop recznie (ikona wieloryba) i kliknij Start Planer jeszcze raz.'
}

function Load-Images {
  Say 'Krok 2 z 4: Planer na tym komputerze'
  $a = docker info --format '{{.Architecture}}'
  $arch = if ($a -match 'aarch64|arm64') { 'arm64' } else { 'amd64' }
  $want = Get-Content "images\planer-$arch.id" -ErrorAction SilentlyContinue
  $have = docker image inspect planer-portal:kit --format '{{.Id}}' 2> $null
  if ($want -and ($want -eq $have)) { Note 'Planer jest juz przygotowany.'; return }
  Note 'Przygotowuje Planer (tylko przy pierwszym uruchomieniu tej wersji) - okolo 1-2 minut.'
  docker load -i "images\planer-$arch.tar" *>> $Log
  if ($LASTEXITCODE -ne 0) { Fail 'Nie udalo sie przygotowac Planera.' }
  Note 'Gotowe.'
}

# The database first, with this kit's passwords (bin/db-passwords.sh, 2026-11-12): a newer kit
# unzipped next to an older one starts on the same data, whose roles still have the older passwords.
function Start-Db {
  docker compose up -d db *>> $Log
  if ($LASTEXITCODE -ne 0) { return $false }
  if (-not (Wait-For 120 { docker compose exec -T db pg_isready -U portal_owner -d portal *> $null; $LASTEXITCODE -eq 0 })) { return $false }
  docker compose exec -T db sh /kit/db-passwords.sh *>> $Log
  return ($LASTEXITCODE -eq 0)
}

# Phase 21 (2026-12-10, the user: "choosing of the provider when we launch the app, so user doesn't
# have to download models that are not required"): Bielik on this computer, or Claude / ChatGPT
# over the internet with an own API key. Asked once; kept outside the kit folder (%APPDATA%\Planer),
# like the secret the API keys are encrypted with - a newer kit keeps both. Same texts as kit.sh.
$PlanerHome = Join-Path $Env:APPDATA 'Planer'
$Choice = Join-Path $PlanerHome 'asystent.txt'
$Secret = Join-Path $PlanerHome 'ai-key-secret.txt'
function AiMode { if (Test-Path $Choice) { return "$(Get-Content $Choice -TotalCount 1)".Trim() } return '' }
function Ensure-Secret {
  New-Item -ItemType Directory -Force -Path $PlanerHome | Out-Null
  if (-not (Test-Path $Secret) -or -not (Get-Content $Secret -TotalCount 1)) {
    $b = New-Object byte[] 32
    [Security.Cryptography.RandomNumberGenerator]::Create().GetBytes($b)
    Set-Content -Path $Secret -Value ([Convert]::ToBase64String($b)) -Encoding ASCII
  }
  $Env:AI_KEY_SECRET = "$(Get-Content $Secret -TotalCount 1)".Trim()
}
function Choose-Assistant {
  docker volume inspect planer_models *> $null
  $here = if ($LASTEXITCODE -eq 0) { ' (Bielik jest juz na tym komputerze)' } else { '' }
  Say 'Wybierz asystenta AI, ktory bedzie pisal lekcje (pytam tylko raz)'
  Note "1 = Bielik na tym komputerze$here"
  Note '    Dziala bez internetu i bez oplat. Za pierwszym razem pobiera ok. 5-7 GB'
  Note '    (okolo 20 minut). Potrzebuje mocnego komputera (najlepiej 16 GB pamieci).'
  Note '2 = Claude lub ChatGPT przez internet'
  Note '    Nic nie pobiera i pisze szybciej. Potrzebny klucz API z konta Anthropic'
  Note '    lub OpenAI. Klucz API to NIE subskrypcja Claude Pro ani ChatGPT Plus -'
  Note '    zaklada sie go osobno i placi za niego osobno, u dostawcy.'
  Note '    Klucz wpiszesz po uruchomieniu, w Planerze: Asystent AI.'
  # Phase 22 (the pilot teacher's prototype: "Kopiuj polecenie - Otworz ChatGPT - Wklej wynik").
  Note '3 = ChatGPT lub Claude w przegladarce, na Twoim koncie'
  Note '    Nic nie pobiera i nie potrzebuje klucza API - wystarczy zwykle konto'
  Note '    (takze Plus lub Pro). Planer daje polecenie do skopiowania, Ty wklejasz'
  Note '    odpowiedz czatu z powrotem.'
  Note 'Zmienisz to pozniej plikiem "Zmien asystenta AI" w folderze Planera.'
  while ($true) {
    $a = "$(Read-Host "`n    Wpisz 1, 2 lub 3 i nacisnij Enter")".Trim()
    if ($a -eq '1') { Set-Content -Path $Choice -Value 'local' -Encoding ASCII; Note 'Wybrano: Bielik na tym komputerze.'; return }
    if ($a -eq '2') { Set-Content -Path $Choice -Value 'cloud' -Encoding ASCII; Note 'Wybrano: Claude lub ChatGPT przez internet.'; return }
    if ($a -eq '3') { Set-Content -Path $Choice -Value 'chat' -Encoding ASCII; Note 'Wybrano: ChatGPT lub Claude w przegladarce.'; return }
  }
}

function PortalUp {
  try { Invoke-WebRequest "$Url/api/version" -UseBasicParsing -TimeoutSec 3 | Out-Null; return $true } catch { return $false }
}

# The model behind Planer: its download (in the background) and loading, from the public status
# the lights use. Ends when the model answers, or after 15 min without a download.
function Wait-Model {
  # Phase 21: Claude / ChatGPT - no model to wait for; the key is entered in Planer.
  # Phase 22: nor for the teacher's own chat.
  if ($Env:KIT_AI -eq 'cloud' -or $Env:KIT_AI -eq 'chat') { return }
  $shown = ''; $d0 = 0; $t0 = 0; $since = 0
  $sw = [Diagnostics.Stopwatch]::StartNew()
  while ($true) {
    $s = $null
    try { $s = Invoke-RestMethod "$Url/api/meta/status" -TimeoutSec 5 } catch { }
    if ($s -and ($s.model -eq 'ready' -or $s.model -eq 'remote')) { break }
    $now = [int]$sw.Elapsed.TotalSeconds
    $dl = if ($s) { $s.download } else { $null }
    if ($dl -and $dl.total -gt 0) {
      $done = [double]$dl.done; $total = [double]$dl.total
      if ($shown -ne 'download') {
        Say "Pobieram asystenta AI Bielik (ok. $(Gb $total) GB, tylko za pierwszym razem)."
        Note 'To zajmie okolo 20 minut - w zaleznosci od szybkosci internetu'
        Note '(przy wolniejszym internecie nawet godzine).'
        Note 'Planer mozesz juz ogladac w przegladarce. Pisanie lekcji zadziala po pobraniu.'
        Note 'Nie usypiaj komputera. To okno mozesz zamknac - pobieranie i tak trwa dalej.'
        $shown = 'download'; $d0 = $done; $t0 = $now
      }
      $eta = ''
      $el = $now - $t0; $got = $done - $d0
      if ($el -ge 20 -and $got -gt 0) {
        $left = ($total - $done) * $el / $got
        $eta = if ($left -lt 60) { ' - juz prawie koniec' } else { " - zostalo ok. $(Mins $left)" }
      }
      Write-Host -NoNewline "`r    Pobrano $(Gb $done) z $(Gb $total) GB ($([math]::Floor($done * 100 / $total))%)$eta        "
      $since = $now
    } else {
      if ($shown -ne 'loading') {
        if ($shown -eq 'download') { Write-Host '' }
        Say 'Wczytuje asystenta AI do pamieci - zwykle 1-3 minuty.'
        $shown = 'loading'; $since = $now
      }
      $t = $now - $since
      if ($t -ge 900) {
        Write-Host ''
        Note 'To trwa dluzej niz zwykle. Sprawdz swiatelka w prawym gornym rogu Planera.'
        return
      }
      Write-Host -NoNewline "`r    czekam... $(Clock $t) "
    }
    Start-Sleep 3
  }
  if ($shown) { Write-Host '' }
  Note 'Asystent AI jest gotowy.'
}

# Phase 23 Stage 1 (the kit in a classroom): the laptop's address in the school's network - the
# adapter with the default gateway, and only a private address (a laptop on a public address
# would otherwise put the pupils' pages on the internet).
function Lan-Ip {
  $c = Get-NetIPConfiguration -ErrorAction SilentlyContinue |
    Where-Object { $_.IPv4DefaultGateway -and $_.NetAdapter.Status -eq 'Up' } | Select-Object -First 1
  if (-not $c) { return $null }
  $ip = ($c.IPv4Address | Select-Object -First 1).IPAddress
  if ($ip -match '^(10\.|192\.168\.|172\.(1[6-9]|2[0-9]|3[01])\.)') { return $ip }
  return $null
}

$ClassUrl = $null
if ($Action -eq 'class') {
  # The pupils' port on the laptop's address in the school's Wi-Fi, and that address in the
  # pupils' links and QR codes. The teacher's Planer stays on this computer; a normal start puts
  # the pupils' port back on it.
  $ip = Lan-Ip
  if (-not $ip) { Fail 'Ten komputer nie jest w sieci szkolnej (Wi-Fi). Polacz sie z siecia i sprobuj ponownie.' }
  $Env:KIT_CLASS_BIND = $ip
  $classPort = if ($Env:KIT_CLASS_PORT) { $Env:KIT_CLASS_PORT } else { '5191' }
  $Env:PUPIL_BASE_URL = "http://${ip}:${classPort}"
  $ClassUrl = "$($Env:PUPIL_BASE_URL)/klasa"
  $Action = 'start'
}

if ($Action -eq 'choose') {
  # "Zmien asystenta AI": the question again, then a normal start with the new choice (a running
  # Planer is updated in place - the data stays).
  if (Test-Path $Choice) { Remove-Item $Choice -Force }
  $Action = 'start'
}

if ($Action -eq 'start') {
  Write-Host ''
  Write-Host '========================================================'
  Write-Host ' PLANER NAUCZYCIELA - uruchamianie'
  Write-Host ' Nie zamykaj tego okna, dopoki nie pojawi sie napis GOTOWE.'
  Write-Host '========================================================'
  if (-not (Get-Command docker -ErrorAction SilentlyContinue)) { Fail 'Brak programu Docker Desktop. Zainstaluj go wedlug pliku CZYTAJ MNIE.' }
  # One start at a time: a second double-click only says that Planer is already starting.
  $mutex = New-Object Threading.Mutex($false, 'PlanerNauczycielaStart')
  if (-not $mutex.WaitOne(0)) {
    Say 'Planer uruchamia sie juz w innym oknie.'
    Note 'Poczekaj na tamto okno - to zamknie sie samo za 10 sekund.'
    Start-Sleep 10
    exit 0
  }
  Set-Content -Path $Log -Value '' -Encoding UTF8
  Start-Docker
  Load-Images
  Say 'Krok 3 z 4: Asystent AI'
  Ensure-Secret
  if (-not (AiMode)) { Choose-Assistant }
  $Env:KIT_AI = AiMode
  $Files = @('-f', 'compose.yml')
  # Phase 22: the teacher's own chat needs no model either (compose.cloud.yml: Bielik not started).
  $noModel = $Env:KIT_AI -eq 'cloud' -or $Env:KIT_AI -eq 'chat'
  if ($noModel) {
    if ($Env:KIT_AI -eq 'chat') { Note 'Asystent AI: ChatGPT lub Claude w przegladarce - nic nie trzeba pobierac.' } else { Note 'Asystent AI: Claude lub ChatGPT przez internet - nic nie trzeba pobierac.' }
    $Files += @('-f', 'compose.cloud.yml')
    Remove-Item Env:COMPOSE_PROFILES -ErrorAction SilentlyContinue
  } else {
    Note 'Asystent AI: Bielik na tym komputerze.'
    Note 'Bielik pobierze sie po uruchomieniu Planera (krok 4) - postep zobaczysz tutaj.'
    # Bielik's services (llama.cpp) are in the `local` profile.
    $Env:COMPOSE_PROFILES = 'local'
  }
  Say 'Krok 4 z 4: Uruchamiam Planer'
  Note 'Za pierwszym razem pobieram jeszcze baze danych - kilka minut.'
  if (-not (Start-Db)) { Fail 'Nie udalo sie uruchomic bazy danych Planera.' }
  docker compose @Files up -d *>> $Log
  if ($LASTEXITCODE -ne 0) { Fail 'Nie udalo sie uruchomic Planera.' }
  if ($noModel) {
    # Switched from Bielik: its containers are stopped; their volume stays for a return.
    $Env:COMPOSE_PROFILES = 'local'
    docker compose stop fetch model *>> $Log
    Remove-Item Env:COMPOSE_PROFILES -ErrorAction SilentlyContinue
  }
  Note 'Czekam, az Planer bedzie gotowy - zwykle do minuty.'
  if (-not (Wait-For 240 { PortalUp })) { Fail 'Planer nie odpowiada. Kliknij Stop Planer, a potem Start Planer jeszcze raz.' }
  # The demo accounts are made (or get this kit's passwords) a few seconds after the portal answers.
  docker compose wait setup *>> $Log
  Start-Process $Url
  Note 'Planer otwiera sie w przegladarce.'
  Wait-Model
  Say "GOTOWE! Planer dziala w przegladarce: $Url"
  Note 'Jesli przegladarka sie nie otworzyla, wpisz ten adres recznie.'
  Note 'Swiatelka w prawym gornym rogu sa zielone, gdy wszystko jest gotowe.'
  if ($Env:KIT_AI -eq 'cloud') { Note 'Klucz API do Claude lub ChatGPT wpisz w Planerze: Asystent AI (u gory strony).' }
  if ($Env:KIT_AI -eq 'chat') { Note 'Lekcje przygotujesz w swoim czacie: Planer da polecenie do skopiowania.' }
  if ($ClassUrl) {
    Say "Lekcja z uczniami: uczniowie w tej samej sieci Wi-Fi wchodza na $ClassUrl"
    Note 'Kod klasy i kod QR sa na stronie klasy w Planerze (Uczniowie: kod klasy).'
    Note 'Zapora systemu Windows moze zapytac o Docker - kliknij Zezwol (sieci prywatne).'
    Note 'Po lekcji kliknij Stop Planer albo zwykly Start Planer - uczniowie nie beda juz mieli dostepu.'
  }
  Note 'Aby zatrzymac Planer, kliknij Stop Planer.'
  Read-Host "`nNacisnij Enter, aby zamknac to okno"
} else {
  if (DockerUp) {
    # Phase 24 C (Phase 20 revision 2, item 14; the user, 2026-12-11): Stop keeps closing Docker
    # Desktop, but a pop-up says so first (plain Latin, as every Windows kit message). It closes
    # itself after a minute, so a Stop with nobody at the screen still finishes.
    try {
      (New-Object -ComObject WScript.Shell).Popup('Zatrzymuje Planer i zamykam Docker Desktop - Twoja praca jest zapisana.', 60, 'Stop Planer', 64) | Out-Null
    } catch { }
    Say 'Zatrzymuje Planer - kilka sekund...'
    # Bielik's containers are in the `local` profile - stopped too.
    $Env:COMPOSE_PROFILES = 'local'
    docker compose stop *>> $Log
    Say 'Zamykam Docker Desktop...'
    docker desktop stop *> $null
  }
  Say 'Planer zatrzymany. Twoja praca jest zapisana - mozesz wylaczyc komputer.'
  Start-Sleep 5
}
