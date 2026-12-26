### id: machine-drafted, awaiting review by native speakers.

routing-standard = Standar
routing-in-use = Dipakai
routing-choose = Pilih cara Vector terhubung.
routing-missing = Versi ini tidak dilengkapi { $network }.
routing-direct-note = Terhubung langsung ke relay dan server.
routing-connected = Terhubung.
routing-bootstrapping-at = Memulai { $percent }%…
routing-bootstrapping = Memulai…
routing-failed = Tidak bisa dimulai.
routing-starting = Memulai…
routing-connected-inside = Terhubung hanya di dalam I2P.
routing-finding-router = Mencari router…
routing-building-tunnels = Membuat tunnel…
routing-not-in-use = Tidak dipakai.
routing-held-call = Akhiri panggilan untuk mengganti jaringan.
routing-held-tor = Tunggu Tor selesai terhubung.
routing-retrying-in = Mencoba lagi dalam { $seconds } detik.
routing-retry-now = Coba lagi sekarang
routing-retry = Coba lagi
routing-choose-title = Pilih jaringan
routing-tor-title = Salurkan lalu lintas lewat Tor
routing-direct-title = Koneksi langsung
routing-route-through = Salurkan lalu lintas lewat { $network }
routing-spoken-connected = { $network } terhubung.
routing-spoken-failed = { $network } tidak bisa dimulai.
routing-spoken-connecting = { $network } sedang menghubungkan.
routing-visit-tor = Kunjungi torproject.org
routing-use = Pakai { $network }

## Tor

routing-tor-external = Pakai Tor yang berjalan
routing-save = Simpan
routing-find = Cari
routing-port = Port
routing-found-tor-browser = Tor Browser ditemukan di port { $port }.
routing-found-tor = Tor ditemukan di port { $port }.
routing-no-tor = Tor tidak ditemukan. Buka Tor Browser atau jalankan tor.
routing-bridges = Pakai bridge
routing-multi-circuit = Banyak sirkuit
routing-bridges-none = Belum ada bridge yang diatur.
routing-bridges-count = { $count } bridge sudah diatur
routing-obfs4-missing = Bridge obfs4 membutuhkan obfs4proxy. Bridge tidak bisa disimpan sebelum program itu terinstal.
routing-bridges-hint = Satu bridge per baris. Disarankan obfs4 (bisa menembus DPI). Format biasa IP:port sidik jari juga bisa untuk bridge privat.
routing-bridges-get = Dapatkan bridge di bridges.torproject.org.
routing-apply-reconnect = Terapkan & hubungkan ulang
routing-circuit-new-tip = Buat sirkuit baru
routing-circuit-new = Baru
routing-circuits = Sirkuit
routing-circuit-active = Sirkuit aktif
routing-circuits-external = Sirkuitnya dibuat oleh Tor yang sedang berjalan itu. Tombol “Baru” memberi tiap server sirkuit yang baru.
routing-circuits-active = sirkuit aktif
routing-circuits-across = untuk { $hosts } relay dan server. Lihat info masing-masing untuk sirkuitnya.
routing-circuit-building = Membuat sirkuit…
routing-circuit-failed = Gagal: { $error }
routing-circuit-none = Tidak ada sirkuit aktif.
routing-hop-guard = Guard
routing-hop-middle = Middle
routing-hop-exit = Exit
routing-hop-onion = Onion
routing-hop-rendezvous = Rendezvous
routing-hop-bridge = { $position } · Bridge

## I2P

routing-connection = Koneksi
routing-test = Uji
routing-router = Router
routing-signs-in-as = Masuk sebagai { $user }.
routing-remove = Hapus
routing-sam-password = Kata sandi SAM
routing-username = Nama pengguna
routing-password = Kata sandi
routing-add-sam-password = Tambah kata sandi SAM
routing-address = Alamat
routing-address-account = relay-mu
routing-address-shared = server lain
routing-new-address = Alamat baru
routing-renew = Perbarui
routing-i2p-only = Hanya I2P
routing-stranded = Tidak ada relay-mu yang ada di I2P.
routing-open-network = Jaringan terbuka
routing-only-note = Hanya server I2P dan alamat I2P yang kamu tambahkan.
routing-outproxies = Outproxy
routing-reset = Reset
routing-move-up = Naikkan
routing-move-down = Turunkan
routing-stale = Data terakhir. I2P tidak terhubung.
routing-on = Aktif
routing-off = Mati
routing-name = Nama
routing-add-outproxy = Tambah outproxy
routing-outproxies-max = Kamu bisa menambahkan sampai { $count } outproxy.
routing-foot = Bisa dipakai dengan i2pd atau Java I2P yang SAM-nya aktif.
routing-health-untried = Belum dicoba
routing-health-resting = Jeda { $minutes } mnt
routing-health-failing = Bermasalah
routing-health-ok = OK
routing-health-ok-except = OK, kecuali port { $ports }
routing-health-refuses = Menolak port { $ports }
routing-health-unreached = Belum pernah terhubung

## Notices

routing-notice-router-unreachable = Router I2P tidak menjawab.
routing-notice-sam-refused = Port itu bukan router I2P.
routing-notice-sam-too-old = Versi router I2P terlalu lama untuk Vector.
routing-notice-sam-auth-required = Router I2P meminta kata sandi.
routing-notice-sam-auth-failed = Router I2P menolak kata sandi.
routing-notice-session-failed = Router I2P tidak bisa membuka sesi.
routing-notice-session-lost = Menghubungkan ulang ke I2P.
routing-notice-tor-failed = Tor tidak bisa terhubung.
routing-notice-not-starting = { $network } tidak bisa dimulai.
routing-notice-unnamed-not-starting = Jaringan tidak bisa dimulai.
routing-notice-stranded = “Hanya I2P” aktif, tetapi tidak ada relay-mu yang ada di I2P.
routing-notice-no-outproxy = Saat ini tidak ada outproxy yang bisa dihubungi.

## Popups, toasts and notes

routing-new-address-toast = Alamat I2P baru sudah dipakai.
routing-port-auto = Otomatis
routing-i2p-only-ask = Aktifkan “Hanya I2P”?
routing-i2p-only-ask-text = Tidak ada relay-mu yang ada di I2P. Tetap aktifkan “Hanya I2P”?
routing-i2p-only-ask-confirm = Aktifkan
routing-outproxy-remove-ask = Hapus { $name }?
routing-outproxy-remove-text = Vector tidak akan memakai outproxy ini lagi.
routing-outproxies-reset-ask = Pakai outproxy bawaan?
routing-outproxies-reset-own = Outproxy yang kamu tambahkan akan dihapus.
routing-outproxies-reset-order = Urutannya kembali seperti semula.
routing-address-copied = Alamat disalin
routing-no-router = Tidak ada router I2P yang menjawab di port { $port }.
routing-switch-i2p-ask = Beralih ke I2P?
routing-switch-i2p-text = { $reason } Tetap beralih?
routing-switch = Beralih
routing-keep-realtime-ask = Lanjutkan sesi mini app?
routing-keep-realtime-text = Sesi ini terhubung langsung, di luar { $network }.
routing-keep-realtime-end = Akhiri supaya semuanya tetap lewat { $network }.
routing-keep = Lanjutkan
routing-end = Akhiri
routing-bridges-add-apply = Tambahkan baris bridge, lalu pilih “Terapkan & hubungkan ulang”.
routing-bridges-add-save = Tambahkan baris bridge, lalu pilih “Simpan”.
routing-bridges-enabling = Mengaktifkan bridge dan menghubungkan ulang…
routing-bridges-disabling = Mematikan bridge dan menghubungkan ulang…
routing-bridges-applying = Menerapkan dan menghubungkan ulang…
routing-bridges-saving = Menyimpan…
routing-bridges-enabled = Bridge aktif. Tor terhubung kembali.
routing-bridges-disabled = Bridge nonaktif. Tor terhubung kembali langsung.
routing-bridges-on = Bridge aktif. Tor akan terhubung lewat bridge.
routing-bridges-off = Bridge nonaktif. Tor akan terhubung langsung.
routing-bridges-saved = Bridge disimpan. Tor akan memakainya.
routing-bridges-applied = Bridge diterapkan. Tor terhubung kembali.
routing-port-range = Masukkan port dari 1 sampai 65535.

## Why a network change was refused

routing-pref-not-loaded = Pengaturan jaringan belum dimuat.
routing-change-before-login = Di sini jaringan hanya bisa diubah sebelum masuk.
routing-finish-signer = Selesaikan atau batalkan dulu koneksi signer.
routing-end-call = Akhiri panggilan untuk mengganti jaringan.
routing-save-failed = Pilihan jaringan tidak bisa disimpan. Pilihan ini berlaku sampai Vector dimulai ulang.
routing-alias-needs-network = Aktifkan Tor atau I2P untuk memeriksa alamat ini.
routing-alias-own-relays = Vector hanya mencari alamat ini untuk relay-mu sendiri.
routing-tor-before-login = Di sini Tor hanya bisa diaktifkan atau dimatikan sebelum masuk.
routing-circuit-timeout = Sirkuit tidak selesai dibuat dalam 20 detik
