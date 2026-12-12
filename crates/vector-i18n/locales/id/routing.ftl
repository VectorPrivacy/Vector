### id: machine-drafted, awaiting review by native speakers.

routing-standard = Standar
routing-in-use = Digunakan
routing-choose = Pilih cara Vector terhubung.
routing-missing = Build ini tidak menyertakan { $network }.
routing-direct-note = Terhubung langsung ke relay dan server.
routing-connected = Terhubung.
routing-bootstrapping-at = Bootstrapping { $percent }%…
routing-bootstrapping = Bootstrapping…
routing-failed = Gagal dimulai.
routing-starting = Memulai…
routing-connected-inside = Terhubung hanya di dalam I2P.
routing-finding-router = Mencari routermu…
routing-building-tunnels = Membangun tunnel…
routing-not-in-use = Tidak digunakan.
routing-held-call = Akhiri panggilan untuk mengganti jaringan.
routing-held-tor = Tunggu Tor selesai terhubung.
routing-retrying-in = Mencoba lagi dalam { $seconds } dtk.
routing-retry-now = Coba lagi sekarang
routing-retry = Coba lagi
routing-choose-title = Pilih Jaringan
routing-tor-title = Rutekan lalu lintas lewat Tor
routing-direct-title = Koneksi Langsung
routing-route-through = Rutekan lalu lintas lewat { $network }
routing-spoken-connected = { $network } terhubung.
routing-spoken-failed = { $network } gagal dimulai.
routing-spoken-connecting = { $network } menghubungkan.
routing-visit-tor = Kunjungi torproject.org
routing-use = Gunakan { $network }

## Tor

routing-tor-external = Pakai Tor yang Berjalan
routing-save = Simpan
routing-find = Cari
routing-port = Port
routing-found-tor-browser = Tor Browser ditemukan di port { $port }.
routing-found-tor = Tor ditemukan di port { $port }.
routing-no-tor = Tor tidak ditemukan. Buka Tor Browser atau jalankan tor.
routing-bridges = Pakai Bridge
routing-multi-circuit = Multi-Sirkuit
routing-bridges-none = Tidak ada bridge yang dikonfigurasi.
routing-bridges-count = { $count } bridge dikonfigurasi
routing-obfs4-missing = Bridge obfs4 membutuhkan obfs4proxy terpasang. Penyimpanan akan gagal sampai tersedia.
routing-bridges-hint = Satu bridge per baris. obfs4 direkomendasikan (melewati DPI). Sidik jari IP:port biasa juga bisa untuk bridge privat.
routing-bridges-get = Dapatkan bridge di bridges.torproject.org.
routing-apply-reconnect = Terapkan & Hubungkan Ulang
routing-circuit-new-tip = Bangun sirkuit baru
routing-circuit-new = Baru
routing-circuits = Sirkuit
routing-circuit-active = Sirkuit Aktif
routing-circuits-external = Tor itu yang membangun sirkuit. Baru memberi setiap server sirkuit segar.
routing-circuits-active = sirkuit aktif
routing-circuits-across = di { $hosts } relay dan server. Sirkuit masing-masing ada di infonya.
routing-circuit-building = Membangun sirkuit…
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
routing-sam-password = Kata Sandi SAM
routing-username = Nama Pengguna
routing-password = Kata Sandi
routing-add-sam-password = Tambah Kata Sandi SAM
routing-address = Alamat
routing-address-account = relay-mu
routing-address-shared = server lain
routing-new-address = Alamat Baru
routing-renew = Perbarui
routing-i2p-only = Hanya I2P
routing-stranded = Tidak ada relay-mu yang ada di I2P.
routing-open-network = Jaringan Terbuka
routing-only-note = Hanya server I2P dan alamat I2P yang kamu tambahkan.
routing-outproxies = Outproxy
routing-reset = Atur Ulang
routing-move-up = Naikkan
routing-move-down = Turunkan
routing-stale = Terakhir diketahui. I2P tidak terhubung.
routing-on = Aktif
routing-off = Mati
routing-name = Nama
routing-add-outproxy = Tambah Outproxy
routing-outproxies-max = Kamu bisa menambah hingga { $count } outproxy.
routing-foot = Bekerja dengan i2pd atau Java I2P dengan SAM diaktifkan.
routing-health-untried = Belum dicoba
routing-health-resting = Istirahat { $minutes } mnt
routing-health-failing = Gagal
routing-health-ok = OK
routing-health-ok-except = OK, kecuali port { $ports }
routing-health-refuses = Menolak port { $ports }
routing-health-unreached = Belum terjangkau

## Notices

routing-notice-router-unreachable = Router I2P tidak menjawab.
routing-notice-sam-refused = Port itu bukan router I2P.
routing-notice-sam-too-old = Router I2P terlalu lama untuk Vector.
routing-notice-sam-auth-required = Router I2P meminta kata sandi.
routing-notice-sam-auth-failed = Router I2P menolak kata sandi.
routing-notice-session-failed = Router I2P tidak bisa membuka sesi.
routing-notice-session-lost = Menghubungkan ulang ke I2P.
routing-notice-tor-failed = Tor tidak bisa terhubung.
routing-notice-not-starting = { $network } tidak mulai.
routing-notice-unnamed-not-starting = Jaringan tidak mulai.
routing-notice-stranded = Hanya I2P aktif dan tidak ada relay-mu yang ada di I2P.
routing-notice-no-outproxy = Tidak ada outproxy yang terjangkau saat ini.

## Popups, toasts and notes

routing-new-address-toast = Alamat I2P baru digunakan.
routing-port-auto = Otomatis
routing-i2p-only-ask = Aktifkan Hanya I2P?
routing-i2p-only-ask-text = Tidak ada relay-mu yang ada di I2P. Tetap aktifkan Hanya I2P?
routing-i2p-only-ask-confirm = Aktifkan
routing-outproxy-remove-ask = Hapus { $name }?
routing-outproxy-remove-text = Vector berhenti memakai outproxy ini.
routing-outproxies-reset-ask = Pakai outproxy bawaan?
routing-outproxies-reset-own = Outproxy milikmu dihapus.
routing-outproxies-reset-order = Urutan bawaan kembali.
routing-address-copied = Alamat disalin
routing-no-router = Tidak ada router I2P yang menjawab di port { $port }.
routing-switch-i2p-ask = Beralih ke I2P?
routing-switch-i2p-text = { $reason } Tetap beralih?
routing-switch = Beralih
routing-keep-realtime-ask = Pertahankan sesi Mini App-mu?
routing-keep-realtime-text = Sesi ini terhubung langsung, di luar { $network }.
routing-keep-realtime-end = Akhiri untuk menjaga semuanya tetap di { $network }.
routing-keep = Pertahankan
routing-end = Akhiri
routing-bridges-add-apply = Tambah baris bridge, lalu Terapkan.
routing-bridges-add-save = Tambah baris bridge, lalu Simpan.
routing-bridges-enabling = Mengaktifkan bridge, menghubungkan ulang…
routing-bridges-disabling = Menonaktifkan bridge, menghubungkan ulang…
routing-bridges-applying = Menerapkan & menghubungkan ulang…
routing-bridges-saving = Menyimpan…
routing-bridges-enabled = Bridge aktif. Tor terhubung kembali.
routing-bridges-disabled = Bridge nonaktif. Tor terhubung kembali secara langsung.
routing-bridges-on = Bridge aktif. Tor akan terhubung lewat bridge.
routing-bridges-off = Bridge nonaktif. Tor akan terhubung langsung.
routing-bridges-saved = Bridge disimpan. Tor akan memakainya.
routing-bridges-applied = Bridge diterapkan. Tor terhubung kembali.
routing-port-range = Masukkan port dari 1 sampai 65535.

## Why a network change was refused

routing-pref-not-loaded = Preferensi jaringan belum dimuat.
routing-change-before-login = Jaringan hanya bisa diubah di sini sebelum masuk.
routing-finish-signer = Selesaikan atau batalkan dulu koneksi penanda tangan.
routing-end-call = Akhiri panggilan untuk mengganti jaringan.
routing-save-failed = Pilihan jaringan tidak bisa disimpan. Berlaku sampai Vector dimulai ulang.
routing-alias-needs-network = Gunakan Tor atau I2P untuk memeriksa alamat ini.
routing-alias-own-relays = Vector mencari ini hanya untuk relay-mu sendiri.
routing-tor-before-login = Tor hanya bisa diganti di sini sebelum masuk.
routing-circuit-timeout = Waktu habis saat membangun/membaca sirkuit (20 dtk)
