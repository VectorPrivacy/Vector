### id: machine-drafted, awaiting review by native speakers.

### A 1:1 call: its window and pill, the controls, and the connection panel.

## What the call is doing, under the other person's name

call-calling = Memanggil…
call-incoming = Panggilan masuk
call-incoming-video = Panggilan video masuk
call-connecting = Menghubungkan…
call-peer-away = Menunggu mereka kembali…
call-reconnecting = Menghubungkan ulang…
# While the other person is muted. $status is the call's status or its running clock.
call-status-muted = { $status } · dibisukan

## Why a call ended

call-ended = Panggilan berakhir
call-ended-declined = Ditolak
call-ended-busy = Sibuk
call-ended-no-answer = Tidak dijawab
call-ended-missed = Panggilan tak terjawab
call-ended-connect-failed = Tidak dapat terhubung
call-ended-disconnected = Koneksi terputus
call-ended-audio-failed = Mikrofon tidak tersedia
call-ended-send-failed = Tidak dapat menjangkau relay
call-ended-elsewhere = Dijawab di perangkat lain

## Controls

call-mic-off = Akses mikrofon dimatikan
call-mic-denied-muted = Kamu dibisukan: Vector tidak punya akses ke mikrofonmu.
call-no-video = Mereka tidak dapat menerima video dari perangkat ini
call-camera-failed = Tidak dapat membuka kamera
call-screen-failed = Tidak dapat membagikan layar
call-not-in-call = Tidak sedang dalam panggilan

## Asking for the microphone, where the system refused it. Each text names where the system
## keeps the setting, as that system words it.

call-mic-access-title = Akses Mikrofon
call-mic-access-text-macos = Vector tidak punya akses ke mikrofonmu. Izinkan di System Settings → Privacy & Security → Microphone, lalu coba lagi.
call-mic-access-text-windows = Vector tidak punya akses ke mikrofonmu. Izinkan di Settings → Privacy → Microphone, lalu coba lagi.
call-mic-access-text-other = Vector tidak punya akses ke mikrofonmu. Izinkan di pengaturan aplikasi perangkatmu, lalu coba lagi.
call-mic-open-settings = Buka Pengaturan
call-mute = Bisukan mikrofon
call-unmute = Aktifkan mikrofon
call-hang-up = Akhiri panggilan
# Where a phone plays the call; each tap moves it to the next.
call-sound-earpiece = Suara: Ponsel
call-sound-headset = Suara: Headset
call-sound-speaker = Suara: Speaker
call-sound-bluetooth = Suara: Bluetooth
call-route-unavailable = Itu tidak tersedia saat ini
call-accept = Terima
call-decline = Tolak
call-open-channel = Buka kanal
call-their-volume = Volume mereka

## How good the connection is

call-quality-excellent = Sangat baik
call-quality-good = Baik
call-quality-fair = Cukup
call-quality-poor = Buruk

## The connection panel. Section headings are shown in capitals.

call-your-voice = Suaramu
call-processing = Pemrosesan suara
call-auto-gain = Gain otomatis
call-echo-cancel = Peredam gema
call-noise-suppress = Peredam bising
call-connection = Koneksi
call-quality = Kualitas
call-measuring = Mengukur…
call-delay = Jeda
# A round trip. $ms is whole milliseconds.
call-delay-ms = { $ms } ms
call-via-relay = lewat relay
call-direct = langsung
call-lost = Audio hilang
    .tip = Saat pembicara harus mengisi bagian yang kosong karena audio terlambat atau hilang
call-lost-none = tidak ada
call-lost-under-one = di bawah 1%
call-bitrate = Bitrate
    .tip = Jumlah data yang dipakai suaramu. Naik saat koneksi bersih dan turun saat paket data hilang
# $kbps is whole kilobits a second.
call-bitrate-kbps = { $kbps } kbit/dtk
call-bitrate-lowered = diturunkan, jaringan menjatuhkan paket
call-bitrate-full = kualitas penuh

## The connection graph and the moment under the pointer

# Before the graph has its first points.
call-graph-measuring = Mengukur koneksi…
# The delay line's key. $ms is the graph's top, in whole milliseconds.
call-graph-delay = jeda, hingga { $ms } ms
call-graph-lost = audio hilang
call-graph-now = sekarang
# How long ago a moment on the graph was. $seconds is a whole number.
call-graph-ago = { $seconds } dtk lalu
call-graph-lost-none = tidak ada yang hilang
call-graph-lost-under-one = hilang di bawah 1%
# $percent is the share of audio lost at that moment.
call-graph-lost-percent = { $percent }% hilang

## Cameras and screens

call-camera-off = Matikan kamera
call-camera-on = Nyalakan kamera
call-screen-stop = Berhenti membagikan layar
call-screen-share = Bagikan layar
call-waiting-camera = Menunggu kamera mereka…
call-waiting-screen = Menunggu layar mereka…
call-fill-window = Penuhi jendela
call-fill-with-camera = Penuhi jendela dengan kamera mereka
# $name is the other person's name.
call-sharing-screen = { $name } membagikan layar
call-their-camera-off = Kamera mereka mati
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
call-frame-rate = Frame rate
# The quality or frame rate the call picks for itself as the connection changes.
call-adaptive = Adaptif
# A frame rate. $fps is frames a second.
call-fps = { $fps } fps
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
call-sound-not-shared = Tidak dibagikan
call-sound-permission = Perlu izin sistem
call-sound-unavailable = Tidak ditawarkan oleh jendela ini
call-their-camera = Kamera mereka
call-their-screen = Layar mereka

## Choosing what to share

call-share-unavailable = Berbagi layar tidak tersedia di sistem ini
call-share-entire-screen = Seluruh layar
# $number counts the screens from 1.
call-share-screen = Layar { $number }
# $title is the window's title; $app is the app it belongs to.
call-share-window = { $title } — { $app }
call-share-screen-gone = Layar sudah tidak ada
call-share-window-closed = Jendela telah ditutup
call-share-pixel-format = Format piksel layar ini tidak didukung
call-in-progress = Panggilan sedang berlangsung

## The camera

call-camera-blocked = Akses kamera diblokir di pengaturan privasi sistemmu
call-camera-silent = Kamera tidak merespons
call-camera-open-failed = Tidak dapat membuka kamera
call-share-looking = Mencari layar dan jendela…
call-share-screens = Layar
call-share-windows = Jendela
call-share-something-else = Bagikan yang lain
call-share-button = Bagikan
