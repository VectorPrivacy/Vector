### id: machine-drafted, awaiting review by native speakers.
### Teks yang ditulis mesin Vector untuk pengguna: kesalahan, status jaringan, kebijakan moderasi.

## Mengunggah file ke server media.

core-upload-stalled-accepted-nothing-bytes = Unggahan macet: { $server } tidak menerima data apa pun selama { $seconds } dtk ({ $sent } dari { $total } byte terkirim)
core-upload-stalled-received-all-bytes = Unggahan macet: { $server } sudah menerima semua { $total } byte, tetapi tidak menjawab dalam { $seconds } dtk
core-upload-request-failed = Gagal mengunggah: { $error }
core-upload-no-upload-attempts-were = Unggahan belum sempat dicoba
core-upload-accepted-upload-but-blob = { $server } menerima unggahan, tetapi file-nya tidak bisa diambil kembali
core-upload-no-media-server-configured = Belum ada server media yang diatur.
core-upload-accept-files = { $host } tidak menerima file { $kind }.
core-upload-refused-files-before = { $host } pernah menolak file berukuran { $size }.
core-upload-today-upload-allowance-used = Jatah unggah { $limit } untuk hari ini di { $host } sudah habis ({ $used } terpakai). Jatah direset pada tengah malam UTC.
core-upload-today-s-upload-allowance-on-is = Jatah unggah untuk hari ini di { $host } sudah habis. Jatah direset pada tengah malam UTC.
core-upload-storage-full-delete-some = Penyimpananmu di { $host } penuh ({ $used } dari { $limit }). Hapus beberapa file di sana, atau pakai server lain.
core-upload-storage-full = Penyimpananmu di { $host } penuh.
core-upload-allows-files-up-account = { $host } membatasi file akunmu hingga { $limit }.
core-upload-accept-file-large = File ini terlalu besar untuk { $host }.
core-upload-accept-kind-file = { $host } tidak menerima jenis file ini.
core-upload-only-takes-uploads-from = { $host } hanya menerima unggahan dari akun Vector yang dikenalnya. { $detail }
core-upload-rate-limiting-try-again = { $host } sedang membatasi unggahanmu. Coba lagi dalam { $seconds } dtk.
core-upload-is-rate-limiting-you-try-again = { $host } sedang membatasi unggahanmu. Coba lagi sebentar lagi.
core-upload-out-space = Ruang penyimpanan { $host } habis.
core-upload-blocked-file = File ini diblokir oleh { $host }.
core-upload-vector-checking-time-relays = Vector sedang mencocokkan waktu dengan relay-mu. Coba lagi sebentar lagi.
core-upload-turn-decentralised-clock-settings = Aktifkan “Jam terdesentralisasi” di Pengaturan, atau atur jam perangkat ini agar diperbarui otomatis.
core-upload-rejected-upload-signature-timestamp = { $host } menolak unggahan karena waktunya tidak cocok. Jam perangkat ini mungkin salah.
core-upload-rejected-upload-authorization = { $host } tidak mengizinkan unggahan ini ({ $detail }).
core-upload-hit-internal-error = Terjadi kesalahan di { $host }.
core-upload-refused-vector-upload-signature = { $host } menolak tanda tangan unggahan Vector ({ $detail }).
core-upload-having-trouble-http = { $host } sedang bermasalah (HTTP { $status }).
core-upload-request-failed-short = Gagal mengunggah
core-upload-cancelled = Unggahan dibatalkan
core-upload-stalled = Unggahan macet
core-upload-stopped-accepting-file-mid = { $host } berhenti menerima file di tengah jalan.
core-upload-could-not-reached = { $host } tidak bisa dihubungi.
core-upload-altered-file-instead-storing = { $host } mengubah file, bukan menyimpannya apa adanya.
core-upload-no-media-server-is-configured-add = Belum ada server media yang diatur. Tambahkan di Pengaturan → Jaringan.
core-upload-no-media-server-accepted = Tidak ada server media yang mau menerima file ini:
core-upload-i2p-only-media-servers = “Hanya I2P” aktif, jadi server mediamu nonaktif.
core-upload-take-uploads-from-account = { $host } tidak menerima unggahan dari akun ini.
core-upload-allows-files-up = { $host } hanya menerima file hingga { $bytes }.
core-upload-invalid-server-url = URL server tidak valid: { $error }
core-upload-clock-slow = Menurut { $host }, jam perangkat ini terlambat sekitar { $span }. { $hint }
core-upload-clock-fast = Menurut { $host }, jam perangkat ini terlalu cepat sekitar { $span }. { $hint }
core-span-seconds = { $count } detik
core-span-minutes = { $count } menit
core-span-hours = { $count } jam
core-span-days = { $count } hari

## Menambahkan server media.

core-media-server-url-cannot-empty = URL tidak boleh kosong
core-media-server-url-must-use-https = URL harus diawali https:// atau http://
core-media-server-url-must-include-host = URL harus berisi nama server
core-media-server-invalid-url = URL tidak valid: { $error }

## Bereaksi terhadap pesan.

core-reaction-message-reached-reaction-limit = Pesan ini sudah mencapai batas reaksi
core-reaction-used-all-new-reactions = Kamu sudah tidak bisa menambah reaksi baru di pesan ini

## Panggilan satu lawan satu.

core-call-calls-not-available = Panggilan tidak tersedia
core-call-voice-available-platform-yet = Panggilan suara belum tersedia di platform ini
core-call-not-available-platform = Tidak tersedia di platform ini
core-call-not-valid-npub = Bukan npub yang valid
core-call-leave-voice-channel-first = Keluar dulu dari kanal suara
core-call-already-call = Kamu sedang dalam panggilan
core-call-no-incoming-call-accept = Tidak ada panggilan masuk
core-call-no-call = Tidak ada panggilan
core-call-they-cannot-receive-video = Dia tidak bisa menerima video
core-call-their-vector-cannot-play = Vector miliknya tidak bisa memutar videomu. Versi yang lebih baru bisa.
core-call-screen-recording-off-vector = Perekaman layar untuk Vector dimatikan di Pengaturan Sistem

## Kanal suara di komunitas.

core-voice-not-call = Kamu tidak ada dalam panggilan ini
core-voice-unavailable = Suara tidak tersedia: { $error }
core-voice-end-call-first = Akhiri dulu panggilanmu
core-voice-channel = Itu bukan kanal suara
core-voice-channel-key-hasn-arrived = Kunci kanal ini belum diterima
core-voice-connect-channel = Kamu tidak bisa bergabung ke panggilan di kanal ini
core-voice-share-video-channel = Kamu tidak bisa membagikan video di kanal ini
core-voice-not-in-that-call = Kamu tidak ada dalam panggilan itu
core-voice-moderator-muted-call = Moderator membisukanmu di panggilan ini
core-voice-moderator-deafened-call = Moderator mematikan suara untukmu di panggilan ini
core-voice-video-ready-call-yet = Video belum siap di panggilan ini
core-voice-they-share-video-here = Dia tidak bisa membagikan video di sini
core-voice-no-such-channel = Kanal tidak ditemukan

## Kebijakan moderasi yang dapat dijadikan titik awal komunitas: nama, deskripsi, contoh, dan pengaturan.

core-preset-one-message = { $count } kecocokan dalam satu pesan
core-preset-window = { $count } kecocokan dalam rentang waktu itu
core-preset-trips = Terpicu pada { $thresholds }.
core-preset-list-matched-whole-words = { $count } kata dalam daftar, dicocokkan sebagai kata utuh kecuali kamu mengapitnya dengan *.
core-preset-link-domains = Domain tautan
core-preset-blocked-subdomains-included = { $count } domain diblokir, termasuk subdomainnya.
core-preset-same-message-repeated = Pesan sama berulang-ulang
core-preset-one-account-posting-same = Satu akun memposting hal yang sama terus-menerus dalam { $minutes } menit. Huruf besar/kecil, tanda baca, dan angka diabaikan, jadi mengubahnya percuma.
core-preset-one-account-posting-the-same-thing = Satu akun memposting hal yang sama terus-menerus. Huruf besar/kecil, tanda baca, dan angka diabaikan, jadi mengubahnya percuma.
core-preset-posting-too-fast = Memposting terlalu cepat
core-preset-one-account-messages-counted = Jumlah pesan satu akun dalam { $seconds } detik mana pun, apa pun isinya.
core-preset-mass-tagging = Penyebutan massal
core-preset-how-many-distinct-people = Berapa banyak orang BERBEDA yang disebut dalam satu pesan. Menyebut orang yang sama berkali-kali dihitung satu.
core-preset-many-accounts-one-line = Banyak akun, satu kalimat
core-preset-more-separate-accounts-posting = { $count } akun atau lebih memposting kalimat yang sama secara bersamaan. Ciri khas raid.
core-preset-join-flood = Banjir anggota baru
core-preset-more-joins-within-minutes = { $count } orang atau lebih bergabung dalam { $minutes } menit.
core-preset-new-account = Akun baru
core-preset-joined-less-than-hours = Bergabung kurang dari { $hours } jam yang lalu.
core-preset-barely-posted = Jarang memposting
core-preset-posted-most = Baru memposting paling banyak { $count } pesan.
core-preset-someone-posts-word-from = Ada yang memposting kata dari daftarmu.
core-preset-words-catch = Kata yang dijaring
core-preset-one-per-line-use = Satu kata per baris. Gunakan *kata* agar cocok juga di dalam kata yang lebih panjang.
core-preset-someone-posts-link-domain = Ada yang memposting tautan ke domain dalam daftarmu.
core-preset-domains-block = Domain yang diblokir
core-preset-one-per-line-matches = Satu domain per baris. Subdomainnya ikut terjaring.
core-preset-one-account-posting-same-thing-over-over = Satu akun memposting hal yang sama terus-menerus dalam setengah jam. Huruf besar/kecil, tanda baca, dan angka diabaikan, jadi mengubahnya percuma.
core-preset-one-message-naming-crowd = Satu pesan yang menyebut banyak orang sekaligus. Yang dihitung adalah orang yang berbeda, jadi dua puluh ping ke satu orang tetap dihitung satu: mengganggu, tetapi bukan raid.
core-preset-one-account-posting-faster = Satu akun memposting lebih cepat daripada orang mengetik pada umumnya, apa pun isinya. Menjaring spammer yang sedikit mengubah teksnya supaya selalu tampak berbeda.
core-preset-over-how-many-seconds = Dalam berapa detik
core-preset-span-counts-within-10 = Rentang waktu penghitungannya. 10 menjaring lonjakan sesaat; 60 menjaring banjir pesan yang terus-menerus.
core-preset-separate-accounts-posting-same = Beberapa akun memposting kalimat yang sama secara bersamaan. Ciri khas raid.
core-preset-vector-defaults = Bawaan Vector
core-preset-raid-detection-running-here = Deteksi raid, sudah aktif di sini. Buka untuk membaca semua syaratnya, atau simpan versimu sendiri.
core-preset-swarm-fresh-accounts-posting = Serbuan akun baru yang memposting kalimat yang sama
core-preset-built-anti-raid-policy = Aturan anti-raid bawaan: mendeteksi raid sejak awal dan memberimu daftar tersangka agar bisa segera ditangani.
core-preset-what-these-rules-do = Fungsi syarat-syarat ini
core-preset-every-rule-runs-here = Semua syarat yang berjalan di sini, secara berurutan.
core-preset-how-much-takes-trip = Seberapa banyak yang memicu suatu syarat, dan seberapa yakin hasilnya.
core-preset-scam-links = Tautan penipuan
core-preset-blocks-link-shorteners-redirectors = Memblokir pemendek dan pengalih tautan yang sering dipakai untuk menyembunyikan penipuan.
core-preset-claim-airdrop-bit-ly = Klaim airdrop di bit.ly/…
core-preset-only-catches-shorteners-bundled = Hanya menjaring pemendek tautan dalam daftar bawaan, ditambah domain yang kamu tambahkan.
core-preset-also-block-these-domains = Blokir juga domain ini
core-preset-one-per-line-bundled = Satu domain per baris. Daftar pemendek tautan bawaan selalu ikut berlaku.
core-preset-never-flag-these-domains = Jangan pernah tandai domain ini
core-preset-own-links-docs-anything = Tautanmu sendiri, dokumen, apa pun yang kamu percaya.
core-preset-no-spam = Anti-spam
core-preset-same-message-over-over = Pesan yang sama berulang kali, dari satu akun atau banyak akun.
core-preset-same-pitch-twelve-times = Promosi yang sama, dua belas kali
core-preset-counts-shapes-not-words = Yang dihitung polanya, bukan katanya: mengubah huruf besar/kecil, tanda baca, atau angka percuma saja bagi spammer.
core-preset-word-filter = Filter kata
core-preset-any-list-words-choose = Daftar kata apa pun yang kamu pilih, dengan pengecualian per kanal.
core-preset-spoilers-slurs-scam-phrase = Spoiler, makian, atau kalimat penipuan
core-preset-whole-words-default-filtering = Secara bawaan mencocokkan kata utuh, jadi memfilter "art" tidak akan kena "start".
core-preset-allowed-these-channels = Diizinkan di kanal ini
core-preset-filter-ignores-these-channels = Filter ini tidak berlaku sama sekali di kanal-kanal ini.
core-preset-mass-tagging-name = Penyebutan massal
core-preset-one-message-names-crowd = Satu pesan yang menyebut banyak orang, bukan satu orang.
core-preset-post-tagging-twelve-people = Satu postingan yang menyebut dua belas orang sekaligus
core-preset-counts-distinct-people-per = Yang dihitung adalah orang yang berbeda di tiap pesan: ping dua puluh kali ke satu orang tetap dihitung satu.
core-preset-announcement-channels-where-tagging = Kanal pengumuman, yang memang dipakai untuk menyebut semua orang.
core-preset-rate-limit = Batas kecepatan
core-preset-too-many-messages-too = Terlalu banyak pesan dalam waktu singkat dari satu akun, apa pun isinya.
core-preset-twelve-messages-ten-seconds = Dua belas pesan dalam sepuluh detik
core-preset-counts-messages-not-content = Yang dihitung jumlah pesan, bukan isinya. Orang yang mengetik cepat di kanal ramai bisa ikut kena, jadi lihat pratinjaunya dulu sebelum mengaktifkan.
core-preset-start-from-scratch = Mulai dari nol
core-preset-empty-policy-name-add = Aturan kosong. Beri nama, tambahkan syarat yang kamu mau, lalu lihat pratinjaunya sebelum ada yang berjalan.
core-preset-whatever-community-actually-needs = Apa pun yang benar-benar dibutuhkan komunitas ini
core-preset-policy-no-rules-catches = Aturan tanpa syarat tidak menjaring apa pun, dan pratinjaunya akan menunjukkan itu.
core-preset-policy-name = Nama aturan
core-preset-what-will-see-list = Yang akan kamu lihat di daftar.
core-preset-add-many-like-any = Tambahkan sebanyak yang kamu mau. Satu syarat saja terpenuhi sudah cukup untuk menindak.
core-preset-these-channels-ignored-entirely = Kanal-kanal ini diabaikan sepenuhnya.
core-preset-new-policy = Aturan baru
core-preset-words = Kata
core-preset-patterns = Pola
core-preset-rules = Syarat
core-preset-expressions = { $count } pola dicocokkan dengan setiap pesan.
core-preset-hits = { $count } kecocokan
core-preset-then = { $first }, lalu { $next }

## Alasan kebijakan moderasi menandai seorang anggota, dalam pratinjaunya.

core-policy-posted-same-message-other = Memposting pesan yang sama dengan { $count } anggota lain: “{ $quoted }”
core-policy-joined-burst = Bergabung bersamaan dengan rombongan { $count } orang
core-policy-barely-posted = Jarang memposting
core-policy-repeated-one-message-times = { $count ->
    [1] Mengulang satu pesan sekali
   *[other] Mengulang satu pesan { $count } kali
}
core-policy-posted-flagged-link = Memposting { $count } tautan yang ditandai
core-policy-posted-flagged-link-s = Memposting { $count } tautan yang ditandai: { $domains }
core-policy-used-time = { $count ->
    [1] Memakai { $name } (sekali)
   *[other] Memakai { $name } ({ $count } kali)
}
core-policy-matched-rule = Cocok dengan syarat { $rule }
core-policy-long-standing-member = Anggota lama
core-policy-sent-messages = Mengirim { $count } pesan dalam { $seconds } dtk

## Alasan pemeriksaan raid mencurigai atau membebaskan seorang anggota.

core-raid-community-owner = Pemilik komunitas
core-raid-holds-role = Punya peran
core-raid-posted-same-message-other = Memposting pesan yang sama dengan { $count } anggota lain
core-raid-joined-last-24h = Bergabung dalam 24 jam terakhir
core-raid-never-posted = Belum pernah memposting
core-raid-only-message = Baru { $count } pesan
core-raid-repeats-one-message = Mengulang satu pesan
core-raid-long-standing-active-member = Anggota lama yang aktif
core-raid-varied-conversation-history = Riwayat percakapannya beragam

## Komunitas: izin, peran, kanal, undangan, dan moderasi.

core-community-svg-supported-community-icons = Ikon dan banner komunitas tidak bisa memakai SVG
core-community-relay-stopped-answering = Relay berhenti merespons
core-community-still-connecting-wait-moment = { $network } masih menghubungkan. Tunggu sebentar, lalu coba lagi.
core-community-none-community-relays-reachable = Tidak ada relay komunitas ini yang bisa diakses lewat { $network }.
core-community-no-relay-accepted-event = Tidak ada relay yang mau menerimanya
core-community-no-relay-accepted-the-event-within = Tidak ada relay yang menerimanya dalam { $seconds } dtk
core-community-only-community-staff-hold = Kunci tulis komunitas ini hanya dipegang stafnya. Minta admin mengangkatmu lagi sebagai staf
core-community-already-invite-link-labeled = Kamu sudah punya tautan undangan berlabel “{ $label }”. Pilih label lain.
core-community-needs-permission = Perlu izin “{ $permission }” untuk melakukan ini ({ $action })
core-community-category-needs-name = Kategori harus punya nama
core-community-holds-most-categories = Satu komunitas hanya bisa punya maksimal { $max } kategori
core-community-no-room-another-category = Tidak ada tempat lagi untuk kategori baru
core-community-no-room-between-those = Tidak ada tempat di antara kedua kategori itu
core-community-no-room-between-those-channels = Tidak ada tempat di antara kedua kanal itu
core-community-category-sets-own-permissions = Kategori ini punya izin sendiri, jadi untuk membuat kanal di dalamnya kamu perlu izin “Kelola peran” di sini
core-community-duplicate-private-channel-read = Kamu tidak bisa menggandakan kanal privat yang tidak bisa kamu baca
core-community-channel-permissions-set-above = Izin kanal ini dibuat oleh peran di atasmu, jadi hanya orang dengan peran lebih tinggi yang bisa menggandakannya
core-community-channel-made-but-not = Kanalnya sudah dibuat, tetapi tidak semuanya ikut tersalin: { $error }
core-community-no-room-order-these = Urutan ini tidak bisa disimpan
core-community-making-channel-private-needs = Untuk menjadikan kanal privat, komunitas harus memakai sistem peran baru
core-community-only-edit-private-channel = Kamu hanya bisa mengedit kanal privat yang bisa kamu baca
core-community-turn-view-channel-back = Aktifkan lagi “Lihat kanal” untuk semua orang sebelum membuat kanal ini publik
core-community-channel-public-every-member = Kanal ini publik, jadi semua anggota sudah bisa membacanya
core-community-channel-is-public-every-member-already = Kanal ini publik, jadi semua anggota sudah bisa membacanya
core-community-not-authorized-manage-channel = Kamu tidak punya izin untuk mengatur akses kanal ini
core-community-channel-no-permission-less = Kanal ini tidak punya peran khusus akses yang bisa diberikan
core-community-channel-public-there-no = Kanal ini publik, jadi tidak ada akses yang bisa dicabut
core-community-owner-supreme-cannot-removed = Pemilik komunitas tidak bisa dikeluarkan
core-community-channel-access-role-not = Peran akses kanal ini belum tersinkron. Coba lagi setelah relay mengirim data komunitas
core-community-we-hold-no-key = Perangkat ini tidak punya kunci kanal ini, jadi kuncinya tidak bisa diganti
core-community-roster-read-whole-no = Daftar anggota tidak terbaca lengkap, jadi belum ada kunci kanal yang diganti
core-community-the-roster-couldn-t-be-read = Daftar anggota tidak terbaca lengkap, jadi belum ada kunci kanal yang diganti. Akan dicoba lagi pada sinkronisasi berikutnya
core-community-too-many-invite-links = Tautan undangan terlalu banyak untuk disinkronkan. Cabut dulu beberapa, atau tunggu sampai kedaluwarsa
core-community-private-channel-key-not = Kunci kanal privat ini belum diterima
core-community-copy-invite-list-read = Salinan daftar undanganmu tidak bisa dibaca, jadi tidak ditimpa: { $error }
core-community-channel-pins-sealed-under = Pesan tersemat di kanal ini dikunci dengan kunci yang tidak kamu punya. Menyematkan pesan baru akan menghapus semuanya
core-community-channel-already-holds-pins = Kanal ini sudah punya { $max } pesan tersemat. Lepas salah satu dulu
core-dm-already-holds-pins = Obrolan ini sudah punya { $max } pesan tersemat. Lepas salah satu dulu.
core-community-message-not-found-device = Pesan itu tidak ada di riwayat perangkat ini
core-community-message-wrap-no-longer = Pesan ini sudah tidak tersedia di relay komunitas
core-community-message-from-key-epoch = Pesan itu memakai kunci lama yang sudah tidak ada di perangkat ini
core-community-message-seal-form-cannot = Pesan jenis ini tidak bisa disematkan
core-community-message-proof-did-not = Keaslian pesan ini tidak bisa dipastikan
core-community-message-from-root-epoch = Pesan itu memakai kunci komunitas lama yang sudah tidak ada di perangkat ini
core-community-no-invite-list-found = Daftar undangannya tidak ditemukan, jadi tidak ada yang bisa dicabut
core-community-control-plane-read-whole = Data komunitas tidak terbaca lengkap
core-community-invite-expired = Undangan ini sudah kedaluwarsa
core-community-invite-link-been-revoked = Tautan undangan ini sudah dicabut
core-community-invite-bundle-not-found = Data undangan tidak ditemukan di relay
core-community-timed-out-here-until = Kamu terkena timeout di sini hingga { $time }
core-community-not-authorized-kick-member = Kamu tidak punya izin untuk mengeluarkan anggota ini
core-community-only-time-out-members = Dengan izin “Timeout anggota”, kamu hanya bisa memberi timeout kepada anggota yang perannya lebih rendah darimu
core-community-nickname-hold-line-breaks = Nama panggilan tidak boleh berisi baris baru atau karakter kontrol
core-community-nickname-most-characters = Nama panggilan maksimal { $max } karakter
core-community-change-nickname-here = Kamu tidak bisa mengganti nama panggilanmu di sini
core-community-only-change-nicknames-members = Dengan izin “Kelola nama panggilan”, kamu hanya bisa mengganti nama panggilan anggota yang perannya lebih rendah darimu
core-community-do-not-outrank-member = Peranmu tidak lebih tinggi dari anggota ini
core-community-rescuing-stranded-members-requires = Untuk memulihkan anggota yang tertinggal, kamu harus bisa mengganti kunci (pemilik atau yang punya izin “Ban anggota”)
core-community-rescue-requires-split-community = Pemulihan hanya bisa dilakukan jika komunitas ini terpecah dan kunci pengelolanya tidak ada
core-community-dissolved-accepts-no-new = Komunitas ini sudah dibubarkan, jadi tindakan moderasi tidak bisa dilakukan lagi
core-community-hide-message-channel = Kamu tidak bisa menyembunyikan pesan itu di kanal ini
core-community-hide-system-channel = Kamu tidak bisa menyembunyikan pesan sistem di kanal ini
core-community-only-owner-dissolve-community = Hanya pemilik yang bisa membubarkan komunitas
core-community-been-dissolved-cannot-founded = Komunitas ini sudah dibubarkan dan tidak bisa dibangun ulang
core-community-founding-requires-ban-permission = Untuk membangun ulang komunitas, kamu perlu izin “Ban anggota” dan peran yang lebih tinggi dari semua anggota yang dikeluarkan
core-community-control-plane-too-deep = Data komunitas ini terlalu besar untuk dibaca seluruhnya saat ini. Pembangunan ulang dihentikan agar tidak ada anggota yang tertinggal.
core-community-do-member = Kamu tidak bisa melakukan itu pada anggota ini
core-community-move-them-voice-channel = Pindahkan ke kanal suara
core-community-banned-from-community = Kamu di-ban dari komunitas ini
core-community-fragment-would-not-open = Ada bagian data yang tidak bisa dibuka, padahal bisa jadi itu yang terbaru. Tidak ada yang disimpan agar tidak menimpanya
core-community-no-relay-we-write = Tidak ada relay-mu yang menjawab
core-community-hold-fragments-refusing-rewrite = Baru { $count } dari { $total } bagian yang terbaca, jadi tidak ada yang ditulis ulang
core-community-tombstone-published-but-relays = Pembubaran sudah dikirim, tetapi belum muncul di relay
core-community-admin-rights-synced-device = Hak adminmu belum tersinkron di perangkat ini. Buka ulang komunitas, lalu coba lagi
core-community-founded-mid-action-epoch = Komunitas dibangun ulang di tengah proses (versi kunci { $old } -> { $new }). Coba lagi
core-community-hold-community-staff-write = Kamu tidak punya kunci tulis staf komunitas ini, jadi belum bisa mengangkat staf
core-community-held-staff-write-key = Kunci tulis staf yang tersimpan untuk komunitas ini rusak. Sinkronkan ulang sebelum mengangkat staf
core-community-only-community-owner-grant = Hanya pemilik komunitas yang bisa memberikan @admin
core-community-only-community-owner-revoke = Hanya pemilik komunitas yang bisa mencabut @admin
core-community-managing-roles-needs-manage = Perlu izin “Kelola peran” untuk mengatur peran
core-community-role-current-state-could = Data terbaru peran ini tidak bisa diambil. Coba lagi setelah relay mengirim data komunitas
core-community-holds-most-roles = Satu komunitas hanya bisa punya maksimal { $max } peran
core-community-there-no-room-beneath = Tidak ada tempat di bawah peranmu untuk peran baru. Atur ulang urutan peran dulu
core-community-give-role-permissions-hold = Kamu tidak bisa memberi peran izin yang tidak kamu miliki
core-community-only-edit-roles-beneath = Kamu hanya bisa mengedit peran di bawah peranmu
core-community-role-channel-changed-once = Kanal suatu peran tidak bisa diganti setelah perannya dibuat
core-community-move-permissions-hold = Kamu tidak bisa memindahkan "{ $role }": peran itu punya izin yang tidak kamu miliki
core-community-still-uses-legacy-roster = Komunitas ini masih memakai daftar anggota versi lama
core-community-roles-read-try-again = Peran komunitas tidak bisa dibaca. Coba lagi
core-community-no-room-left-bottom = Tidak ada tempat lagi di bagian bawah. Atur ulang urutan peran dulu
core-community-only-move-roles-beneath = Kamu hanya bisa memindahkan peran di bawah peranmu, dan hanya ke posisi di bawah peranmu
core-community-no-room-between-those-roles-move = Tidak ada tempat di antara kedua peran itu. Pindahkan dulu peran di sebelahnya
core-community-moving-there-would-take = Memindahkan "{ $role }" ke sana akan mencabutnya dari anggota yang tidak bisa kamu beri peran itu
core-community-only-delete-roles-beneath = Kamu hanya bisa menghapus peran di bawah peranmu
core-community-give-everyone-permissions-hold = Kamu tidak bisa memberi semua orang izin yang tidak kamu miliki
core-community-only-channel-permissions-set = Hanya izin kanal yang bisa diatur per kanal
core-community-no-such-channel-category = Kanal atau kategori tidak ditemukan
core-community-owner-holds-every-permission = Pemilik punya semua izin di mana pun
core-community-only-set-permissions-hold = Kamu hanya bisa mengatur izin yang kamu miliki, untuk peran dan anggota di bawahmu
core-community-syncing-swaps-permissions-set = Sinkronisasi mengubah izin yang tidak bisa kamu atur. Minta orang yang bisa
core-community-change-who-see-private = Kamu tidak bisa mengubah siapa yang bisa melihat kanal privat ini, karena kamu sendiri tidak punya akses.
core-community-device-hold-channel-key = Perangkat ini tidak punya kunci kanal itu
core-community-active-signer-account = Signer yang aktif bukan untuk akun ini
core-community-roster-read-whole-no-key-delivered = Daftar anggota tidak terbaca lengkap, jadi tidak ada kunci yang dikirim
core-community-only-owner-moves-community = Hanya pemilik yang bisa mengalihkan komunitas ke sistem peran baru
core-community-already-uses-new-roles = Komunitas ini sudah memakai sistem peran baru
core-community-moves-new-roles-most = Komunitas hanya bisa beralih ke sistem peran baru jika punya paling banyak { $max } kanal
core-community-too-many-roles-carry = Terlalu banyak peran untuk dipindahkan
core-community-the-control-plane-couldn-t-be = Data komunitas tidak terbaca lengkap, jadi tidak ada yang diubah
core-community-member-holds-permissions-their = Anggota ini punya izin yang tidak kamu miliki, jadi pengaturan buatannya tidak bisa dipertahankan. Minta orang yang punya izin itu
core-community-member-decided-more-than = Pengaturan buatan anggota ini terlalu banyak untuk satu catatan, jadi tidak ada yang diubah
core-community-member-earlier-record-being = Catatan lama anggota ini belum tersedia di relay, jadi tidak ada yang diubah. Coba lagi sebentar lagi
core-community-only-owner-sets-owner = Hanya pemilik yang bisa mengatur perannya sendiri
core-community-owner-holds-roles-only = Pemilik hanya bisa punya peran di sistem peran baru
core-community-only-change-roles-members = Kamu hanya bisa mengubah peran anggota di bawahmu
core-community-grant-beneath-own-role = Kamu tidak bisa memberikan "{ $role }": peran itu tidak berada di bawah peranmu
core-community-remove-beneath-own-role = Kamu tidak bisa mencabut "{ $role }": peran itu tidak berada di bawah peranmu
core-community-member-holds-most-roles = Satu anggota hanya bisa punya maksimal { $max } peran
core-community-give-opens-access-someone = Kamu tidak bisa memberikan { $what }, karena itu membuka { $channels } yang tidak bisa kamu akses. Minta orang yang punya akses, atau dapatkan aksesnya dulu.
core-community-member-current-grant-could = Data peran terbaru anggota ini tidak bisa diambil. Coba lagi setelah relay mengirim data komunitas
core-community-editing-banlist-needs-ban = Perlu izin “Ban anggota” untuk mengubah daftar ban
core-community-you-do-not-outrank-a-member = Peranmu tidak lebih tinggi dari salah satu anggota yang mau di-ban
core-community-private-channel-details-sealed = Detail kanal privat ini dikunci dengan kunci yang tidak ada di perangkat ini
core-community-history-read-full-try = Riwayat komunitas ini tidak terbaca lengkap. Coba lagi sebentar lagi

## Memindahkan komunitas ke relay baru, langkah demi langkah.

core-move-relay-address = { $address } bukan alamat relay
core-move-community-needs-least-one = Komunitas harus punya setidaknya satu relay
core-move-community-lists-most-relays = Satu komunitas hanya bisa mencantumkan maksimal { $max } relay
core-move-answer = { $relay } tidak menjawab
core-move-account-changed-during-move = Akun berganti di tengah pemindahan
core-move-accept-which-concord-community = { $relay } tidak menerima { $what }, yang dibutuhkan komunitas Concord, jadi tidak ada yang diubah. Pesan dari relay: { $error }
core-move-rate-limiting-check-relay = Relay itu membatasi kiriman saat diperiksa. Relay yang membuang data ketika sibuk akan membuat postingan komunitas ini hilang saat sedang ramai.
core-move-said-saved-test-but = { $relay } mengaku sudah menyimpan { $what } percobaan, tetapi tidak bisa mengirimkannya kembali, jadi tidak ada yang diubah.{ $load }
core-move-only-reached-over-device = { $relay } hanya bisa diakses lewat { $kind }, sedangkan perangkat ini sedang tidak memakai { $kind }. Karena tidak bisa diperiksa, tidak ada yang diubah.
core-move-checking = Memeriksa { $relay }
core-move-checking-relays = Memeriksa { $count } relay
core-move-copying-message-history-far = Menyalin riwayat pesan ({ $count } sejauh ini)
core-move-refused-some-message-history = { $relay } menolak sebagian riwayat pesan ({ $error })
core-move-catching-up-anything-posted = Mengejar pesan yang masuk selama pemindahan
core-move-channel-histories-read-whole = Riwayat { $count } kanal tidak terbaca lengkap dari relay lama, jadi sebagian postingan lama mungkin tidak ada di relay baru
core-move-reading-community-from-relays = Membaca komunitas dari relay-nya
core-move-none-relays-could-read = Tidak ada relay-nya yang bisa dibaca
core-move-read-end = Data dari { $relay } tidak terbaca sampai selesai
core-move-read-whole = Datanya tidak terbaca lengkap
core-move-community-rules-read-full = Data komunitas ini tidak terbaca lengkap ({ $error }), jadi tidak ada yang diubah.
core-move-parts-community-history-read = { $count } bagian riwayat komunitas tidak terbaca lengkap dari relay lamanya
core-move-copying-community-structure = Menyalin struktur komunitas
core-move-accept-all-community-events = { $relay } tidak menerima semua data komunitas, jadi tidak ada yang diubah. Pesan dari relay: { $error }
core-move-confirming-holds = Memastikan { $relay } sudah menyimpannya
core-move-accepted-community-events-but = { $relay } menerima data komunitas, tetapi tidak bisa mengirimkan semuanya kembali, jadi tidak ada yang diubah.
core-move-announcing-move = Mengumumkan pemindahan
core-move-community-no-longer-held = Komunitas ini sudah tidak ada di perangkat ini
core-move-community-relays-changed-while = Relay komunitas berubah di tengah pemindahan ini, jadi tidak ada yang diumumkan. Coba lagi
core-move-none-current-relays-took = Tidak ada relay saat ini yang menerima pengumumannya, jadi anggota tidak akan tahu soal pemindahan ini dan tidak ada yang diubah ({ $error })
core-move-take-announcement = { $relay } tidak menerima pengumuman ({ $error })
core-move-updating-community-list = Memperbarui daftar komunitasmu

## Memposting di kanal komunitas.

core-channel-join-calls-channel = Kamu tidak bisa bergabung ke panggilan di kanal ini
core-channel-only-channel-writers-post = Hanya orang yang punya izin menulis di kanal ini yang bisa memposting di sini

## Membuka kunci dan mengenkripsi data.

core-crypto-account-changed-before-write = Akun berganti sebelum data ini disimpan, dan kuncinya sudah terkunci kembali
core-crypto-decryption-failed-wrong-key = Gagal mendekripsi (kunci salah atau data rusak)
core-crypto-account-key-derivation-from = Kunci akun ini dibuat oleh Vector versi lebih baru. Perbarui Vector untuk membukanya
core-crypto-account-key-derivation-record = Data untuk membuka kunci akun ini rusak
core-crypto-account-encryption-changed-while = Enkripsi akun ini berubah saat sedang dibuka. Masukkan PIN lagi
core-crypto-incorrect-password = Kata sandi salah
core-crypto-encryption-failed = Gagal mengenkripsi: { $error }
core-crypto-file-too-large-encrypt = File ini terlalu besar untuk dienkripsi sebagai satu lampiran (lebih dari 64 GiB)
core-crypto-refusing-download-name-outside = Unduhan ditolak karena namanya mengarah ke luar folder unduhan
core-crypto-file-changed-while-being = File ini berubah saat sedang dikirim. Lampirkan lagi untuk mengirimnya.

## Menghapus pesan.

core-delete-account-changed-before-deletion = Akun berganti sebelum penghapusan ditandatangani

## Paket emoji.

core-emoji-pack-not-found-any = Paket tidak ditemukan di relay mana pun
core-emoji-equip-most-packs-remove = Kamu bisa memasang maksimal { $max } paket. Lepas salah satu untuk menambah yang lain.
core-emoji-pack-hold-most-emojis = Satu paket maksimal berisi { $max } emoji.
core-emoji-cannot-delete-pack-own = Kamu tidak bisa menghapus paket yang bukan milikmu
core-emoji-account-swapped-during-reorder = Dibatalkan karena akun berganti saat urutan sedang diubah

## Mengirim pesan dan file.

core-send-too-large-send-once = Terlalu besar untuk dikirim: { $size } setelah dienkripsi, padahal relay hanya menerima maksimal 64 KB
core-send-read-file = Gagal membaca file: { $error }
core-send-upload-failed = Gagal mengunggah:
core-send-upload-failed-error = Gagal mengunggah: { $error }
core-send-no-relay-accepted-message = Tidak ada relay yang menerima pesan ini.
core-send-failed-send-dm-after = Pesan langsung gagal dikirim setelah { $max } percobaan (tidak ada relay yang menerimanya)
core-send-invalid-npub = npub tidak valid: { $error }

## I2P: router, jembatan SAM, dan outproxy.

core-i2p-service-port-i2p-sam = Layanan di port { $port } bukan bridge SAM I2P.
core-i2p-sam-port = SAM { $version } di port { $port }
core-i2p-not-answering = Tidak menjawab
core-i2p-building = Membuat jalur… { $seconds } dtk
core-i2p-off-i2p-only = Mati (Hanya I2P)
core-i2p-no-outproxy-answering = Tidak ada outproxy yang menjawab
core-i2p-through = Lewat { $name }
core-i2p-not-used-yet = Belum digunakan
core-i2p-reach-i2p-router-127 = Tidak bisa menghubungi router I2P di 127.0.0.1:{ $port }.
core-i2p-router-open-session = Router-mu tidak bisa membuka sesi: { $error }
core-i2p-lost-i2p-session-reconnecting = Sesi I2P terputus. Menghubungkan ulang.
core-i2p-refused-port = Menolak port { $port } ({ $code })
core-i2p-busy = Sibuk ({ $code })
core-i2p-router-closed-session = Router menutup sesi
core-i2p-router-closed-connection = Router menutup koneksi
core-i2p-no-router-answered-port = Tidak ada router yang menjawab di port { $port }
core-i2p-found-router-sam = Router ditemukan. SAM { $version }.
core-i2p-no-router-answered-on-this-port = Tidak ada router yang menjawab di port ini.
core-i2p-port-sam-bridge = Port ini bukan bridge SAM.
core-i2p-router-asks-sam-username = Router-mu meminta nama pengguna dan kata sandi SAM.
core-i2p-router-turned-down-sam = Router-mu menolak nama pengguna atau kata sandi SAM.
core-i2p-router-sam-too-old = Versi SAM di router-mu terlalu lama. Vector memerlukan 3.2 atau lebih baru.
core-i2p-router-speaks-sam-vector = Router-mu memakai SAM { $version }. Vector memerlukan 3.2 atau lebih baru.
core-i2p-looking = Mencari…
core-i2p-tunnels = Tunnel
core-i2p-ready = Siap
core-i2p-waiting = Menunggu…

## Menyiapkan gambar untuk dikirim.

core-image-svg-images-supported-use = Gambar SVG tidak didukung. Gunakan PNG, JPEG, GIF, atau WebP
core-image-not-image-vector-read = Vector tidak bisa membaca gambar ini. Gunakan PNG, JPEG, GIF, atau WebP
core-image-read-strip-metadata = { $format } ini tidak bisa dibaca, jadi metadatanya tidak bisa dihapus
core-image-x-too-many-pixels = Gambar ini berukuran { $width }x{ $height }. Pikselnya terlalu banyak untuk diproses ulang
core-image-brought-under-kb = Gambar ini tidak bisa diperkecil sampai di bawah { $size } KB
core-image-gif-declares-x-canvas = GIF ini berukuran { $width }x{ $height }. Maksimal 4096x4096

## Mencari tujuan pengiriman pesan langsung.

core-inbox-i2p-only-their-inbox = “Hanya I2P” aktif, jadi relay kotak masuknya nonaktif.
core-inbox-their-inbox-relays-only = Relay kotak masuknya hanya bisa diakses lewat { $network }.
core-inbox-none-their-inbox-relays = Relay kotak masuknya tidak bisa diakses di jaringan ini.
core-inbox-i2p-only-vector-find = “Hanya I2P” aktif, jadi Vector tidak bisa menemukan relay kotak masuknya.
core-inbox-vector-find-their-inbox = Vector tidak bisa menemukan relay kotak masuknya di jaringan ini.

## Komunitas, file, dan pesan.

core-app-dms-no-per-message = Pesan langsung tidak bisa diberi batas waktu satu per satu
core-app-only-own-author-withdraw = Reaksi hanya bisa ditarik oleh orang yang memberikannya
core-app-empty-image-file = File gambarnya kosong
core-app-no-blossom-servers-configured = Belum ada server Blossom yang diatur
core-app-not-vector-invite-link = Bukan tautan undangan Vector
core-app-community-been-dissolved-invite = Komunitas ini sudah dibubarkan, jadi undangannya dihapus
core-app-npub-hex-pubkey = { $bot } bukan npub atau kunci publik hex
core-app-empty-file = File kosong
core-app-community-been-dissolved = Komunitas ini sudah dibubarkan
core-app-reacted-message-not-found = Pesan yang diberi reaksi tidak ditemukan
core-app-message-not-found-already = Pesan tidak ditemukan (mungkin sudah dihapus)
core-app-no-such-channel-community = Kanal tidak ditemukan di komunitas ini
core-app-private-channel-no-key = Kunci kanal privat ini belum ada (menunggu kunci baru dikirim)
core-app-moderation-tools-require-concord = Alat moderasi hanya tersedia di komunitas Concord v2
core-app-policies-require-concord-v2 = Aturan hanya tersedia di komunitas Concord v2
core-app-policy-exceeds-maximum-document = Aturan ini melebihi ukuran maksimum
core-app-none-relays-answered = Tidak ada relay-mu yang menjawab
core-app-founding-requires-concord-v2 = Hanya komunitas Concord v2 yang bisa dibangun ulang
core-app-kicking-requires-concord-v2 = Mengeluarkan anggota hanya bisa di komunitas Concord v2
core-app-pins-only-available-concord = Pesan tersemat hanya tersedia di komunitas Concord v2
core-app-message-not-pinned = Pesan itu tidak sedang disematkan
core-app-pin-carries-no-attachment = Pesan tersemat ini tidak punya lampiran
core-app-roles-need-concord-v2 = Peran hanya tersedia di komunitas Concord v2
core-app-new-roles-channel-access = Di sistem peran baru, akses kanal diatur di kanalnya
core-app-needs-concord-v2-community = Ini hanya tersedia di komunitas Concord v2
core-app-rescuing-requires-concord-v2 = Pemulihan anggota hanya tersedia di komunitas Concord v2
core-app-community-image-url-refused = URL gambar komunitas ditolak: { $error }
core-app-community-image-too-large = Gambar komunitas terlalu besar
core-app-community-image-failed-integrity = Gambar komunitas rusak atau sudah diubah
core-app-relay-address = { $relay } bukan alamat relay
core-app-voice-relay-https-address = { $relay }: relay suara adalah alamat https://
core-app-most-voice-relays = Maksimal { $max } relay suara
core-app-join-leave-messages-go = Pesan bergabung dan keluar harus dikirim ke kanal obrolan
core-app-new-members-start-public = Kanal pertama anggota baru harus berupa kanal teks atau forum yang publik
core-app-send-uncompressed-share = { $error }; kirim tanpa kompresi untuk membagikannya apa adanya
core-app-invalid-nsec = nsec tidak valid: { $error }

## File yang disimpan di perangkat ini.

core-media-file-changed-while-being = File ini berubah saat sedang dipindahkan
core-media-keep-file = Tidak bisa menyimpan file: { $error }

## Alamat web yang menolak dikunjungi Vector.

core-net-only-http-urls-allowed = Hanya URL HTTP(S) yang diizinkan
core-net-private-internal-ip-addresses = Alamat IP privat/internal tidak diizinkan
core-net-local-hostnames-not-allowed = Nama host lokal tidak diizinkan
core-net-vector-open-local-proxy = Vector tidak bisa membuka proxy lokalnya.
core-net-network-changed = Jaringan berubah.

## Pratinjau postingan Nostr dalam pesan.

core-embed-not-post-article-video = Ini bukan rujukan ke postingan, artikel, atau video
core-embed-not-found-any-relay = Tidak ditemukan di relay mana pun
core-embed-repost-say-what-reposted = Posting ulang ini tidak menyebutkan postingan aslinya
core-embed-reposted-post-wasn-found = Postingan aslinya tidak ditemukan
core-embed-unsupported-nostr-event-kind = Jenis konten Nostr ini tidak didukung (kind { $kind })

## Notifikasi saat pratinjau pesan disembunyikan.

core-notify-sent-message = Mengirim pesan
core-notify-sent-you-a-message = Mengirimimu pesan
core-notify-new-message = Pesan baru
core-notify-received-message = Ada pesan baru untukmu

## Obrolan yang disematkan.

core-pins-pin-up-chats-unpin = Kamu bisa menyematkan hingga { $max } obrolan. Lepas salah satu dulu
core-pins-chat-not-pinned = Obrolan itu tidak sedang disematkan

## Profil.

core-profile-relays-one-vector-read = Vector tidak bisa membaca profilmu di relay, jadi profilnya dibiarkan apa adanya
core-profile-find-profile-relays = Profilmu tidak ditemukan di relay-mu
core-profile-read-profile-from-relays = Tidak bisa membaca profilmu dari relay-mu

## Rail komunitas dan foldernya.

core-rail-arranged-newer-version-vector = Bilah komunitas ini diatur oleh Vector versi yang lebih baru
core-rail-holds-most-folders = Bilah komunitas hanya bisa berisi maksimal { $max } folder
core-rail-no-such-folder = Folder tidak ditemukan
core-rail-no-such-row = Item tidak ditemukan
core-rail-no-such-community = Komunitas tidak ditemukan

## Mengunduh file.

core-download-file-exceeds-maximum-download = File melebihi ukuran unduhan maksimum
core-download-cancelled = Unduhan dibatalkan
core-download-failed-prepare-download = Gagal menyiapkan unduhan
core-download-failed-save-download = Gagal menyimpan unduhan

## Pesan sementara.

core-expiry-message-already-expired = Pesan itu sudah kedaluwarsa

## Signer jarak jauh.

core-signer-network-changed-try-again = Jaringan berubah. Coba lagi.
core-signer-connected-yet = Signer-mu belum terhubung.
core-signer-invalid-bunker-url = URL bunker tidak valid: { $error }

## Sematan menu mulai.

core-start-pinned = Itu tidak bisa disematkan
core-start-pins-were-arranged-newer = Sematanmu diatur oleh Vector versi yang lebih baru. Perbarui Vector untuk mengubahnya
core-start-holds-up-pins = Menu utama hanya bisa berisi hingga { $max } sematan

## Pengaturan yang disinkronkan antar perangkat.

core-sync-archive-full-chats = Arsip penuh ({ $max } obrolan)
core-sync-still-syncing-settings-try = Pengaturanmu masih disinkronkan. Coba lagi sebentar lagi
core-sync-list-full-would-no = Daftar ini sudah penuh dan tidak muat lagi

## Tor: menghubungkan, bridge, dan layanan onion.

core-tor-exit-timed-out-reaching = Exit Tor terlalu lama menghubungi server ini.
core-tor-timed-out-building-path = Tor terlalu lama membuat jalur. Coba lagi.
core-tor-server-refused-connection-from = Server ini menolak koneksi dari Tor.
core-tor-no-tor-exit-allows = Tidak ada exit Tor yang mengizinkan port ini.
core-tor-exit-find-server = Exit Tor tidak bisa menemukan server ini.
core-tor-exit-reach-server = Exit Tor tidak bisa menghubungi server ini.
core-tor-server-closed-connection = Server ini menutup koneksi.
core-tor-relays-busy-try-again = Relay Tor sibuk. Coba lagi.
core-tor-onion-service-found = Layanan onion ini tidak bisa ditemukan.
core-tor-onion-service-online-right = Layanan onion ini sedang offline.
core-tor-reach-onion-service = Tidak bisa menghubungi layanan onion ini.
core-tor-onion-service-answered-incorrectly = Layanan onion ini memberi jawaban yang salah.
core-tor-onion-service-needs-key = Layanan onion ini memerlukan kunci yang tidak dimiliki Vector.
core-tor-onion-address-valid = Alamat onion itu tidak valid.
core-tor-reach-server = Tor tidak bisa menghubungi server ini.
core-tor-needs-data-directories = Tor memerlukan folder datanya.
core-tor-timed-out-after = Tor tidak merespons setelah { $seconds } dtk.
core-tor-closed-connection = Tor menutup koneksi.
core-tor-program-port-tor = Program di port ini bukan Tor.
core-tor-refused-vector-connection = Tor menolak koneksi Vector.
core-tor-answered-incorrectly = Tor memberi jawaban yang salah.
core-tor-exit-policy-refused-connection = Exit Tor tidak mengizinkan koneksi ini.
core-tor-exit-reach-server-network = Exit Tor tidak bisa menghubungi jaringan server ini.
core-tor-onion-service-descriptor-invalid = Data layanan onion ini tidak valid.
core-tor-waiting-tor-port-open = Menunggu Tor di port { $port }. Buka Tor Browser atau jalankan tor.
core-tor-waiting-tor-open-tor = Menunggu Tor. Buka Tor Browser atau jalankan tor.
core-tor-vector-built-without-tor = Vector versi ini dibuat tanpa fitur `tor`.
core-tor-install-via-brew-install = Instal lewat `brew install obfs4proxy`.
core-tor-install-via-apt-install = Instal lewat `apt install obfs4proxy` (atau pengelola paket di distromu).
core-tor-download-obfs4proxy-exe-from = Unduh `obfs4proxy.exe` dari torproject.org dan tambahkan ke PATH.
core-tor-obfs4-supported-android-yet = Obfs4 belum didukung di Android.
core-tor-install-obfs4proxy-platform-add = Instal `obfs4proxy` untuk platformmu dan tambahkan ke PATH.
core-tor-obfs4-bridges-configured-but = Bridge obfs4 sudah diatur, tetapi `obfs4proxy` (atau `lyrebird`) tidak ditemukan. { $hint }
core-tor-not-running = Tor tidak berjalan

## Memindahkan akun ke perangkat lain.

core-transfer-code-look-right-number = Kodenya sepertinya salah. Kode terdiri dari angka dan tiga kata, misalnya 7-orbit-lemon-stage.
core-transfer-one-code-words-check = "{ $word }" tidak termasuk kata kode. Periksa ejaannya.
core-transfer-account-no-key-device = Perangkat ini tidak punya kunci akun ini untuk dipindahkan
core-transfer-newer-transfer-replaced-one = Pemindahan ini digantikan oleh yang lebih baru
core-transfer-no-transfer-running = Tidak ada pemindahan yang sedang berjalan
core-transfer-codes-match-check-code = Kodenya tidak cocok. Periksa kodenya, lalu coba lagi.
core-transfer-another-device-tried-use = Ada perangkat lain yang mencoba memakai kode ini, jadi pemindahan dihentikan. Mulai lagi dengan kode baru.
core-transfer-both-devices-signed-new = Kedua perangkat sudah masuk. Di perangkat baru, pilih “Masuk dengan perangkat lain” di layar masuk.
core-transfer-neither-device-signed-signed = Kedua perangkat belum masuk. Di perangkat yang sudah masuk, buka Pengaturan dan pilih “Masuk di perangkat lain”.
core-transfer-other-device-running-different = Versi Vector di perangkat lain berbeda. Perbarui keduanya, lalu coba lagi.
core-transfer-declined-other-device = Pemindahan ditolak di perangkatmu yang lain.
core-transfer-account-arrive-intact-nothing = Data akun yang diterima tidak utuh, jadi tidak ada yang disimpan. Coba lagi.
core-transfer-number-entered-wrong-too = Angkanya terlalu sering salah dimasukkan. Mulai lagi.
core-transfer-something-went-wrong-between = Terjadi masalah di antara kedua perangkat. Coba lagi.
core-transfer-both-devices-same-side = Kedua perangkat punya peran yang sama dalam pemindahan ini. Salah satunya harus sudah masuk, dan yang lain harus baru.
core-transfer-the-number-was-entered-wrong-too = Angkanya terlalu sering salah dimasukkan di perangkatmu yang lain. Mulai lagi.
core-transfer-other-device-stopped-waiting = Perangkatmu yang lain berhenti menunggu. Mulai lagi.
core-transfer-cancelled-other-device = Pemindahan dibatalkan di perangkatmu yang lain.
core-transfer-lost-connection-relays-check = Koneksi ke relay terputus. Periksa koneksimu dan pastikan jam perangkat ini sudah benar.
core-transfer-nothing-happened-while-transfer = Pemindahan dihentikan karena lama tidak ada aktivitas. Mulai lagi kapan pun kamu siap.
core-transfer-code-expired-start-again = Kodenya sudah kedaluwarsa. Mulai lagi untuk mendapatkan kode baru.
core-transfer-reach-relays-check-connection = Tidak bisa menghubungi relay. Periksa koneksimu, lalu coba lagi.

## Cara Vector terhubung: jaringan, alamat, dan statusnya.

core-network-valid-server-address = Itu bukan alamat server yang valid.
core-network-enter-b32-i2p-address = Masukkan alamat .b32.i2p.
core-network-enter-onion-address = Masukkan alamat .onion.
core-network-addresses-supported-yet = Alamat { $kind } belum didukung.
core-network-already-running = Sudah ada jaringan yang berjalan.
core-network-add-up-8-outproxies = Kamu bisa menambahkan hingga 8 outproxy.
core-network-enter-name-up-32 = Masukkan nama maksimal 32 karakter.
core-network-enter-b32-i2p-i2p = Masukkan alamat .b32.i2p atau .i2p.
core-network-outproxy-already-list = Outproxy ini sudah ada dalam daftar.
core-network-keep-one-outproxy-turn = Biarkan setidaknya satu outproxy aktif, atau nyalakan “Hanya I2P”.
core-network-save-applies-until-vector = Ini tidak bisa disimpan, jadi hanya berlaku sampai Vector dimulai ulang.
core-network-vector-still-connecting = Vector masih menghubungkan.
core-network-still-connecting = { $network } masih menghubungkan.
core-network-cant-reach-tor = Tidak bisa menghubungi Tor di 127.0.0.1:{ $port }.
core-network-i2p-name-router-address = Nama I2P ini tidak ada di buku alamat router-mu. Gunakan alamat .b32.i2p-nya.
core-network-i2p-address-online-right = Alamat I2P ini sedang offline.
core-network-outproxy-reach-server = Outproxy { $name } tidak bisa menghubungi server ini.
core-network-no-outproxy-here-allows = Tidak ada outproxy di sini yang mengizinkan port { $port }.
core-network-timed-out = Waktu tunggu habis.
core-network-use-wss-ws-i2p = Gunakan wss://, atau ws:// untuk alamat .i2p atau .onion.
core-network-relay-url-must-include = URL relay harus berisi nama server
core-network-server-only-reachable-over = Server ini hanya bisa diakses lewat { $network }.
core-network-vector-reach-addresses-yet = Vector belum bisa mengakses alamat { $network }.
core-network-i2p-only-server-off = “Hanya I2P” aktif, jadi server ini nonaktif.
core-network-i2p-reach-bare-ip = I2P tidak bisa mengakses alamat IP secara langsung.
core-network-local-addresses-reachable-over = Alamat lokal tidak bisa diakses lewat I2P.
core-network-blocked = Diblokir: { $detail }
core-network-inside = Di dalam { $network }
core-network-through-onion-address = Lewat alamat onion miliknya
core-network-through-i2p-address = Lewat alamat I2P miliknya
core-network-through-tor = Lewat Tor
core-network-through-outproxy = Lewat outproxy { $name }
core-network-through-an-outproxy = Lewat outproxy
core-network-build-include = Versi ini tidak dilengkapi { $network }.
core-network-look-up-i2p-only = Tidak bisa dicari dalam mode “Hanya I2P”.
core-network-relay-no-onion-address = Relay ini tidak mencantumkan alamat onion.
core-network-relay-no-i2p-address = Relay ini tidak mencantumkan alamat I2P.
core-network-relay-onion-address = Relay ini mencantumkan alamat onion.
core-network-relay-i2p-address = Relay ini mencantumkan alamat I2P.
core-network-checked-serves = Sudah diperiksa. Alamat ini mengarah ke { $host }.
core-network-address-serve-vector-use = Alamat ini tidak mengarah ke { $host }. Vector tidak akan memakainya.
core-network-connect-check-address = Hubungkan { $network } dulu untuk memeriksa alamat ini.
core-network-server-no-onion-address = Server ini belum punya alamat onion.
core-network-server-no-i2p-address = Server ini belum punya alamat I2P.
core-network-cancelled = Dibatalkan.

## Wallpaper obrolan.

core-wallpaper-image-too-large-mb = Gambar terlalu besar ({ $size } MB). Wallpaper maksimal { $max } MB.
core-wallpaper-wallpapers-must-image-files = Wallpaper harus berupa file gambar.
core-wallpaper-svg-too-complex-use = SVG itu terlalu rumit untuk dijadikan wallpaper.
core-wallpaper-no-wallpaper-preview-publish = Belum ada wallpaper yang dipilih. Pilih gambar dulu.
core-wallpaper-upload-failed = Gagal mengunggah wallpaper: { $error }
core-wallpaper-send-wallpaper-check-relays = Wallpaper gagal dikirim. Pastikan relay yang sama-sama dipakai olehmu dan kontakmu bisa dihubungi, lalu coba lagi. ({ $error })
core-wallpaper-download-failed = Gagal mengunduh wallpaper: { $error }
core-wallpaper-remove-wallpaper-check-relays = Wallpaper gagal dihapus. Pastikan relay yang sama-sama dipakai olehmu dan kontakmu bisa dihubungi, lalu coba lagi. ({ $error })

## Yang dapat diminta Mini App.

core-permission-read-clipboard = Baca papan klip
core-permission-write-clipboard = Tulis papan klip
core-permission-autoplay-media = Putar media otomatis
core-permission-screen-capture = Rekam layar
core-permission-midi-devices = Perangkat MIDI
core-permission-keep-screen = Biarkan layar menyala
core-permission-speaker-selection = Pilihan speaker
core-permission-light-sensor = Sensor cahaya
core-permission-access-microphone-voice-chat = Mengakses mikrofonmu untuk obrolan suara atau rekaman
core-permission-access-camera-video-calls = Mengakses kameramu untuk panggilan video atau foto
core-permission-access-device-location = Mengakses lokasi perangkatmu
core-permission-read-text-from-clipboard = Membaca teks dari papan klipmu
core-permission-copy-text-clipboard = Menyalin teks ke papan klipmu
core-permission-enter-fullscreen-mode = Beralih ke layar penuh
core-permission-automatically-play-audio-video = Memutar audio dan video secara otomatis
core-permission-capture-screen-window = Merekam layar atau jendelamu
core-permission-connect-midi-instruments-controllers = Terhubung ke instrumen dan pengontrol MIDI
core-permission-play-video-floating-window = Memutar video di jendela mengambang
core-permission-prevent-screen-from-sleeping = Mencegah layar mati sendiri
core-permission-choose-which-speaker-use = Memilih speaker untuk memutar audio
core-permission-detect-device-acceleration-movement = Mendeteksi percepatan dan gerakan perangkat
core-permission-detect-device-rotation-orientation = Mendeteksi rotasi dan orientasi perangkat
core-permission-access-compass-magnetic-field = Mengakses data kompas dan medan magnet
core-permission-detect-ambient-light-levels = Mendeteksi tingkat cahaya di sekitar
core-permission-connect-bluetooth-devices = Terhubung ke perangkat Bluetooth
core-permission-camera = Kamera
core-permission-location = Lokasi
core-permission-fullscreen = Layar penuh
core-permission-accelerometer = Akselerometer
core-permission-gyroscope = Giroskop
core-permission-magnetometer = Magnetometer
core-permission-bluetooth = Bluetooth

## Mini App.

core-miniapp-listing-keeps-app-id = ID aplikasi yang sudah terdaftar tidak bisa diganti
core-miniapp-only-publisher-edit-listing = Hanya penerbitnya yang bisa mengedit info aplikasi ini
core-miniapp-realtime-unavailable = Koneksi real-time tidak tersedia: { $error }
core-miniapp-not-community-channel = Bukan kanal komunitas
core-miniapp-invalid-mini-app = Mini app tidak valid: { $error }
core-miniapp-invalid-manifest-too-large = Manifes tidak valid: terlalu besar
core-miniapp-invalid-manifest = Manifes tidak valid: { $error }
core-search-prepare-failed = Gagal menyiapkan pencarian: { $error }
core-search-query-failed = Gagal menjalankan pencarian: { $error }
core-signer-not-answering = Signer-mu tidak menjawab. Pastikan signer terbuka dan online.
core-signer-undecided = Signer-mu tidak mendapat jawaban tepat waktu. Setujui permintaannya di sana, lalu coba lagi.
core-signer-relays-unreachable = Tidak satu pun relay signer-mu bisa dihubungi. Periksa koneksimu.
core-signer-declined = Signer-mu menolak ini.
core-signer-dismissed = Signer-mu ditutup sebelum memberi jawaban.
core-signer-needs-foreground = Signer-mu butuh persetujuanmu. Buka Vector dan coba lagi.
core-signer-missing = Aplikasi signer-mu sudah tidak terinstal. Instal ulang, lalu coba lagi.
