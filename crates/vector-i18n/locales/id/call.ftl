### id: machine-drafted, awaiting review by native speakers.

### A 1:1 call: its window and pill, the controls, and the connection panel.

## What the call is doing, under the other person's name

call-calling = Memanggil…
call-incoming = Panggilan masuk
call-incoming-video = Panggilan video masuk
call-connecting = Menghubungkan…
call-peer-away = Menunggu dia kembali…
call-reconnecting = Menghubungkan ulang…
# While the other person is muted. $status is the call's status or its running clock.
call-status-muted = { $status } · dibisukan

## Why a call ended

call-ended = Panggilan berakhir
call-ended-declined = Ditolak
call-ended-busy = Sibuk
call-ended-no-answer = Tidak dijawab
call-ended-missed = Panggilan tak terjawab
call-ended-connect-failed = Tidak bisa terhubung
call-ended-disconnected = Koneksi terputus
call-ended-audio-failed = Mikrofon tidak tersedia
call-ended-send-failed = Tidak bisa menghubungi relay
call-ended-elsewhere = Dijawab di perangkat lain

## Controls

call-mic-off = Akses mikrofon mati
call-mic-denied-muted = Kamu dibisukan: Vector tidak punya akses ke mikrofonmu.
call-no-video = Dia tidak bisa menerima video dari perangkat ini
call-camera-failed = Tidak bisa membuka kamera
call-screen-failed = Tidak bisa membagikan layar
call-not-in-call = Tidak sedang dalam panggilan

## Asking for the microphone, where the system refused it. Each text names where the system
## keeps the setting, as that system words it.

call-mic-access-title = Akses mikrofon
call-mic-access-text-macos = Vector tidak punya akses ke mikrofonmu. Izinkan di Pengaturan Sistem → Privasi & Keamanan → Mikrofon, lalu coba lagi.
call-mic-access-text-windows = Vector tidak punya akses ke mikrofonmu. Izinkan di Pengaturan → Privasi → Mikrofon, lalu coba lagi.
call-mic-access-text-other = Vector tidak punya akses ke mikrofonmu. Izinkan di pengaturan aplikasi pada perangkatmu, lalu coba lagi.
call-mic-open-settings = Buka pengaturan
call-mute = Bisukan mikrofon
call-unmute = Aktifkan mikrofon
call-hang-up = Akhiri panggilan
# Where a phone plays the call; each tap moves it to the next.
call-sound-earpiece = Suara: Telepon
call-sound-headset = Suara: Headset
call-sound-speaker = Suara: Speaker
call-sound-bluetooth = Suara: Bluetooth
call-route-unavailable = Saat ini tidak tersedia
call-accept = Terima
call-decline = Tolak
call-open-channel = Buka kanal
call-their-volume = Volume suaranya

## How good the connection is

call-quality-excellent = Sangat baik
call-quality-good = Baik
call-quality-fair = Cukup
call-quality-poor = Buruk
call-weak-connection = Koneksi lambat atau ada paket data yang hilang

## The connection panel. Section headings are shown in capitals.

call-your-voice = Suaramu
call-processing = Pemrosesan suara
call-auto-gain = Gain otomatis
call-echo-cancel = Peredam gema
call-noise-suppress = Peredam bising
call-connection = Koneksi
call-quality = Kualitas
call-measuring = Mengukur…
call-delay = Delay
# A round trip. $ms is whole milliseconds.
call-delay-ms = { $ms } ms
call-via-relay = lewat relay
call-direct = langsung
call-lost = Audio hilang
    .tip = Saat suara harus ditambal karena audionya terlambat atau hilang
call-lost-none = tidak ada
call-lost-under-one = kurang dari 1%
call-bitrate = Bitrate
    .tip = Banyaknya data yang dipakai suaramu. Naik saat koneksi lancar dan turun saat ada paket data yang hilang
# $kbps is whole kilobits a second.
call-bitrate-kbps = { $kbps } kbit/dtk
call-bitrate-lowered = diturunkan, ada paket data yang hilang di jaringan
call-bitrate-full = kualitas penuh

## The connection graph and the moment under the pointer

# Before the graph has its first points.
call-graph-measuring = Mengukur koneksi…
# The delay line's key. $ms is the graph's top, in whole milliseconds.
call-graph-delay = delay, hingga { $ms } ms
call-graph-lost = audio hilang
call-graph-now = sekarang
# How long ago a moment on the graph was. $seconds is a whole number.
call-graph-ago = { $seconds } dtk lalu
call-graph-lost-none = tidak ada yang hilang
call-graph-lost-under-one = kurang dari 1% hilang
# $percent is the share of audio lost at that moment.
call-graph-lost-percent = { $percent }% hilang

## Cameras and screens

call-camera-off = Matikan kamera
call-camera-on = Nyalakan kamera
call-screen-stop = Berhenti membagikan layar
call-screen-share = Bagikan layar
call-waiting-camera = Menunggu kameranya…
call-waiting-screen = Menunggu layarnya…
call-fill-window = Penuhi jendela
call-fill-with-camera = Penuhi jendela dengan kameranya
# $name is the other person's name.
call-sharing-screen = { $name } sedang membagikan layar
call-their-camera-off = Kameranya mati
call-restore = Kembali ke jendela panggilan (Esc)
# Swaps which of their pictures fills the window.
call-swap = Tukar

## The panel's picture blocks. Headings are shown in capitals.

call-camera-quality = Kualitas kamera
call-screen-quality = Kualitas berbagi layar
# What a picture of ours is sending. $size is its width×height, like 1280×720.
call-video-stats = { $size } · { $fps } fps · { $kbps } kbit/dtk
# What one of their pictures arrives as. $size is its width×height, like 1280×720.
call-video-size = { $size } · { $fps } fps
# The quality or frame rate the call picks for itself as the connection changes.
call-adaptive = Adaptif
call-rung-low = Rendah
call-rung-medium = Sedang
call-rung-high = Tinggi
call-rung-best = Terbaik
call-rung-ultra = Ultra
# The shared window, and a button to pick another.
call-window = Jendela
call-window-change = Ganti…
# Whether the shared window's sound goes with it.
call-sound = Suara
call-sound-sharing = Dibagikan
call-share-window-audio = Bagikan audio jendela
call-share-system-audio = Bagikan audio sistem
call-sound-not-shared = Tidak dibagikan
call-sound-permission = Butuh izin sistem
call-sound-unavailable = Tidak tersedia untuk jendela ini
call-their-camera = Kameranya
call-their-screen = Layarnya

## Choosing what to share

call-share-unavailable = Berbagi layar tidak tersedia di sistem ini
call-share-needs-portal = Berbagi layar di desktop ini memerlukan PipeWire dan xdg-desktop-portal
call-share-desktop-asks = Desktop-mu akan menanyakan layar atau jendela mana yang mau dibagikan.
call-share-entire-screen = Seluruh layar
# $number counts the screens from 1.
call-share-screen = Layar { $number }
# $title is the window's title; $app is the app it belongs to.
call-share-window = { $title } — { $app }
call-share-screen-gone = Layarnya sudah tidak ada
call-share-window-closed = Jendelanya sudah ditutup
call-share-pixel-format = Format piksel layar ini tidak didukung
call-in-progress = Panggilan sedang berlangsung

## The camera

call-camera-blocked = Akses kamera diblokir di pengaturan privasi sistemmu
call-camera-silent = Kamera tidak merespons
call-camera-open-failed = Tidak bisa membuka kamera
call-share-looking = Mencari layar dan jendela…
call-share-screens = Layar
call-share-windows = Jendela
call-share-something-else = Bagikan yang lain
call-share-button = Bagikan

call-stream-quality = Kualitas siaran
call-stream-screen = Layar
call-stream-camera = Kamera
call-stream-sharp = Teks tajam
call-stream-smooth = Gerakan mulus
call-stream-full-size = Ukuran penuh
call-stream-spec = { $size } · { $fps } fps · { $rate } Mbit/dtk
call-stream-chip = { $size } · { $fps } fps
call-stream-auto-note = Mengikuti koneksi Anda
call-stream-watching = Menonton: { $count } · sekitar { $rate } Mbit/dtk dari unggahan Anda
call-stream-copies = Setiap penonton mendapat salinannya sendiri, jadi makin banyak penonton, makin besar unggahan Anda terpakai.
call-stream-relay = Lewat relay, jadi ditahan di { $rate } Mbit/dtk agar suara tetap jernih.
