### ms: machine-drafted, awaiting review by native speakers.

routing-standard = Standard
routing-in-use = Sedang digunakan
routing-choose = Pilih cara Vector bersambung.
routing-missing = Binaan ini tidak termasuk { $network }.
routing-direct-note = Bersambung terus ke geganti dan pelayan.
routing-connected = Bersambung.
routing-bootstrapping-at = Memulakan { $percent }%…
routing-bootstrapping = Memulakan…
routing-failed = Gagal bermula.
routing-starting = Bermula…
routing-connected-inside = Bersambung di dalam I2P sahaja.
routing-finding-router = Mencari penghala anda…
routing-building-tunnels = Membina terowong…
routing-not-in-use = Tidak digunakan.
routing-held-call = Tamatkan panggilan untuk menukar rangkaian.
routing-held-tor = Tunggu Tor selesai bersambung.
routing-retrying-in = Mencuba semula dalam { $seconds }s.
routing-retry-now = Cuba semula sekarang
routing-retry = Cuba semula
routing-choose-title = Pilih Rangkaian
routing-tor-title = Halakan trafik melalui Tor
routing-direct-title = Sambungan Terus
routing-route-through = Halakan trafik melalui { $network }
routing-spoken-connected = { $network } bersambung.
routing-spoken-failed = { $network } gagal bermula.
routing-spoken-connecting = { $network } sedang bersambung.
routing-visit-tor = Lawati torproject.org
routing-use = Gunakan { $network }

## Tor

routing-tor-external = Guna Tor yang Sedang Berjalan
routing-save = Simpan
routing-find = Cari
routing-port = Port
routing-found-tor-browser = Tor Browser ditemui pada port { $port }.
routing-found-tor = Tor ditemui pada port { $port }.
routing-no-tor = Tiada Tor ditemui. Buka Tor Browser atau mulakan tor.
routing-bridges = Guna Jambatan
routing-multi-circuit = Berbilang Litar
routing-bridges-none = Tiada jambatan dikonfigurasikan.
routing-bridges-count = { $count ->
   *[other] { $count } jambatan dikonfigurasikan
}
routing-obfs4-missing = Jambatan obfs4 memerlukan obfs4proxy dipasang. Penyimpanan akan gagal sehingga ia tersedia.
routing-bridges-hint = Satu jambatan setiap baris. obfs4 disyorkan (memintas DPI). Cap jari IP:port biasa juga berfungsi untuk jambatan persendirian.
routing-bridges-get = Dapatkan jambatan di bridges.torproject.org.
routing-apply-reconnect = Terap & Sambung Semula
routing-circuit-new-tip = Bina litar baharu
routing-circuit-new = Baharu
routing-circuits = Litar
routing-circuit-active = Litar Aktif
routing-circuits-external = Tor itu yang membina litar. Baharu memberi setiap pelayan litar yang segar.
routing-circuits-active = { $count ->
   *[other] litar aktif
}
routing-circuits-across = { $hosts ->
   *[other] merentasi { $hosts } geganti dan pelayan. Litar setiap satu ada dalam maklumatnya.
}
routing-circuit-building = Membina litar…
routing-circuit-failed = Gagal: { $error }
routing-circuit-none = Tiada litar aktif.
routing-hop-guard = Pengawal
routing-hop-middle = Tengah
routing-hop-exit = Keluar
routing-hop-onion = Onion
routing-hop-rendezvous = Pertemuan
routing-hop-bridge = { $position } · Jambatan

## I2P

routing-connection = Sambungan
routing-test = Uji
routing-router = Penghala
routing-signs-in-as = Log masuk sebagai { $user }.
routing-remove = Buang
routing-sam-password = Kata Laluan SAM
routing-username = Nama Pengguna
routing-password = Kata Laluan
routing-add-sam-password = Tambah Kata Laluan SAM
routing-address = Alamat
routing-address-account = geganti anda
routing-address-shared = pelayan lain
routing-new-address = Alamat Baharu
routing-renew = Baharui
routing-i2p-only = I2P Sahaja
routing-stranded = Tiada geganti anda berada pada I2P.
routing-open-network = Rangkaian Terbuka
routing-only-note = Hanya pelayan I2P dan alamat I2P yang anda tambah.
routing-outproxies = Proksi Keluar
routing-reset = Tetap Semula
routing-move-up = Alih ke atas
routing-move-down = Alih ke bawah
routing-stale = Terakhir diketahui. I2P tidak bersambung.
routing-on = Hidup
routing-off = Mati
routing-name = Nama
routing-add-outproxy = Tambah Proksi Keluar
routing-outproxies-max = Anda boleh menambah sehingga { $count } proksi keluar.
routing-foot = Berfungsi dengan i2pd atau Java I2P dengan SAM dihidupkan.
routing-health-untried = Belum dicuba
routing-health-resting = Berehat { $minutes }m
routing-health-failing = Gagal
routing-health-ok = OK
routing-health-ok-except = OK, kecuali port { $ports }
routing-health-refuses = Menolak port { $ports }
routing-health-unreached = Belum dicapai

## The line over the chat list while the network holds traffic back.

routing-notice-router-unreachable = Penghala I2P tidak menjawab.
routing-notice-sam-refused = Port itu bukan penghala I2P.
routing-notice-sam-too-old = Penghala I2P terlalu lama untuk Vector.
routing-notice-sam-auth-required = Penghala I2P meminta kata laluan.
routing-notice-sam-auth-failed = Penghala I2P menolak kata laluan.
routing-notice-session-failed = Penghala I2P tidak dapat membuka sesi.
routing-notice-session-lost = Menyambung semula ke I2P.
routing-notice-tor-failed = Tor tidak dapat bersambung.
routing-notice-not-starting = { $network } tidak bermula.
routing-notice-unnamed-not-starting = Rangkaian tidak bermula.
routing-notice-stranded = I2P Sahaja hidup dan tiada geganti anda berada pada I2P.
routing-notice-no-outproxy = Tiada proksi keluar yang boleh dicapai sekarang.

## Routing's popups, toasts and notes

routing-new-address-toast = Alamat I2P baharu sedang digunakan.
routing-port-auto = Auto
routing-i2p-only-ask = Hidupkan I2P Sahaja?
routing-i2p-only-ask-text = Tiada geganti anda berada pada I2P. Hidupkan I2P Sahaja juga?
routing-i2p-only-ask-confirm = Hidupkan
routing-outproxy-remove-ask = Buang { $name }?
routing-outproxy-remove-text = Vector berhenti menggunakan proksi keluar ini.
routing-outproxies-reset-ask = Guna proksi keluar terbina dalam?
routing-outproxies-reset-own = Proksi keluar anda sendiri dibuang.
routing-outproxies-reset-order = Susunan terbina dalam kembali.
routing-address-copied = Alamat disalin
routing-no-router = Tiada penghala I2P menjawab pada port { $port }.
routing-switch-i2p-ask = Tukar ke I2P?
routing-switch-i2p-text = { $reason } Tukar juga?
routing-switch = Tukar
routing-keep-realtime-ask = Kekalkan sesi Apl Mini anda?
routing-keep-realtime-text = Ia bersambung terus, di luar { $network }.
routing-keep-realtime-end = Tamatkannya untuk mengekalkan segalanya pada { $network }.
routing-keep = Kekalkan
routing-end = Tamat
routing-bridges-add-apply = Tambah baris jambatan, kemudian Terap.
routing-bridges-add-save = Tambah baris jambatan, kemudian Simpan.
routing-bridges-enabling = Mendayakan jambatan, menyambung semula…
routing-bridges-disabling = Menyahdayakan jambatan, menyambung semula…
routing-bridges-applying = Menerap & menyambung semula…
routing-bridges-saving = Menyimpan…
routing-bridges-enabled = Jambatan didayakan. Tor disambung semula.
routing-bridges-disabled = Jambatan dinyahdayakan. Tor disambung semula secara terus.
routing-bridges-on = Jambatan hidup. Tor akan bersambung melaluinya.
routing-bridges-off = Jambatan mati. Tor akan bersambung secara terus.
routing-bridges-saved = Jambatan disimpan. Tor akan menggunakannya.
routing-bridges-applied = Jambatan diterap. Tor disambung semula.
routing-port-range = Masukkan port daripada 1 hingga 65535.

## Why a network change was refused

routing-pref-not-loaded = Keutamaan rangkaian belum dimuatkan.
routing-change-before-login = Rangkaian hanya boleh ditukar di sini sebelum log masuk.
routing-finish-signer = Selesaikan atau batalkan sambungan penandatangan dahulu.
routing-end-call = Tamatkan panggilan untuk menukar rangkaian.
routing-save-failed = Tidak dapat menyimpan pilihan rangkaian. Ia terpakai sehingga Vector dimulakan semula.
routing-alias-needs-network = Gunakan Tor atau I2P untuk menyemak alamat ini.
routing-alias-own-relays = Vector hanya mencarinya untuk geganti anda sendiri.
routing-tor-before-login = Tor hanya boleh ditukar di sini sebelum log masuk.
routing-circuit-timeout = Tamat masa membina/membaca litar (20s)
