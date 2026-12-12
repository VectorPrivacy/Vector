### id: machine-drafted, awaiting review by native speakers.
### Teks yang ditulis mesin Vector untuk pengguna: kesalahan, status jaringan, kebijakan moderasi.

## Mengunggah file ke server media.

core-upload-stalled-accepted-nothing-bytes = Unggahan macet: { $server } tidak menerima apa pun selama { $seconds } dtk ({ $sent } dari { $total } byte terkirim)
core-upload-stalled-received-all-bytes = Unggahan macet: { $server } menerima seluruh { $total } byte tetapi tidak menjawab dalam { $seconds } dtk
core-upload-request-failed = Permintaan unggah gagal: { $error }
core-upload-no-upload-attempts-were = Tidak ada percobaan unggah yang dilakukan
core-upload-accepted-upload-but-blob = { $server } menerima unggahan tetapi blob tidak dapat diambil
core-upload-no-media-server-configured = Tidak ada server media yang dikonfigurasi.
core-upload-accept-files = { $host } tidak menerima file { $kind }.
core-upload-refused-files-before = { $host } pernah menolak file berukuran { $size }.
core-upload-today-upload-allowance-used = Kuota unggah { $limit } hari ini di { $host } sudah habis ({ $used } telah diunggah). Kuota direset pada tengah malam UTC.
core-upload-today-s-upload-allowance-on-is = Kuota unggah hari ini di { $host } sudah habis. Kuota direset pada tengah malam UTC.
core-upload-storage-full-delete-some = Penyimpananmu di { $host } penuh ({ $used } dari { $limit }). Hapus beberapa file di sana, atau gunakan server lain.
core-upload-storage-full = Penyimpananmu di { $host } penuh.
core-upload-allows-files-up-account = { $host } mengizinkan file hingga { $limit } untuk akunmu.
core-upload-accept-file-large = { $host } tidak menerima file sebesar ini.
core-upload-accept-kind-file = { $host } tidak menerima jenis file ini.
core-upload-only-takes-uploads-from = { $host } hanya menerima unggahan dari akun Vector yang dikenalnya. { $detail }
core-upload-rate-limiting-try-again = { $host } membatasi lajumu; coba lagi dalam { $seconds } dtk.
core-upload-is-rate-limiting-you-try-again = { $host } membatasi lajumu; coba lagi sebentar lagi.
core-upload-out-space = Ruang penyimpanan { $host } habis.
core-upload-blocked-file = { $host } memblokir file ini.
core-upload-vector-checking-time-relays = Vector sedang memeriksa waktu dengan relay-mu; coba lagi sebentar lagi.
core-upload-turn-decentralised-clock-settings = Aktifkan Jam Terdesentralisasi di Pengaturan, atau atur jam perangkat ini agar diperbarui otomatis.
core-upload-rejected-upload-signature-timestamp = { $host } menolak stempel waktu tanda tangan unggahan — jam perangkat ini mungkin salah.
core-upload-rejected-upload-authorization = { $host } menolak otorisasi unggahan ({ $detail }).
core-upload-hit-internal-error = { $host } mengalami kesalahan internal.
core-upload-refused-vector-upload-signature = { $host } menolak tanda tangan unggahan Vector ({ $detail }).
core-upload-having-trouble-http = { $host } sedang bermasalah (HTTP { $status }).
core-upload-request-failed-short = Permintaan unggah gagal
core-upload-cancelled = Unggahan dibatalkan
core-upload-stalled = Unggahan macet
core-upload-stopped-accepting-file-mid = { $host } berhenti menerima file di tengah jalan.
core-upload-could-not-reached = { $host } tidak dapat dijangkau.
core-upload-altered-file-instead-storing = { $host } mengubah file alih-alih menyimpannya.
core-upload-no-media-server-is-configured-add = Tidak ada server media yang dikonfigurasi. Tambahkan satu di Pengaturan → Jaringan.
core-upload-no-media-server-accepted = Tidak ada server media yang menerima file:
core-upload-i2p-only-media-servers = Hanya-I2P aktif, jadi server medianya nonaktif.
core-upload-take-uploads-from-account = { $host } tidak menerima unggahan dari akun ini.
core-upload-allows-files-up = { $host } mengizinkan file hingga { $bytes }.
core-upload-invalid-server-url = URL server tidak valid: { $error }
core-upload-clock-slow = { $host } menyatakan jam perangkat ini lambat sekitar { $span }. { $hint }
core-upload-clock-fast = { $host } menyatakan jam perangkat ini cepat sekitar { $span }. { $hint }
core-span-seconds = { $count ->
   *[other] { $count } detik
}
core-span-minutes = { $count ->
   *[other] { $count } menit
}
core-span-hours = { $count ->
   *[other] { $count } jam
}
core-span-days = { $count ->
   *[other] { $count } hari
}

## Menambahkan server media.

core-media-server-url-cannot-empty = URL tidak boleh kosong
core-media-server-url-must-use-https = URL harus menggunakan https:// atau http://
core-media-server-url-must-include-host = URL harus menyertakan host
core-media-server-invalid-url = URL tidak valid: { $error }

## Bereaksi terhadap pesan.

core-reaction-message-reached-reaction-limit = Pesan ini telah mencapai batas reaksi
core-reaction-used-all-new-reactions = Kamu telah menggunakan semua reaksi baru pada pesan ini

## Panggilan satu lawan satu.

core-call-calls-not-available = Panggilan tidak tersedia
core-call-voice-available-platform-yet = Suara belum tersedia di platform ini
core-call-not-available-platform = Tidak tersedia di platform ini
core-call-not-valid-npub = Bukan npub yang valid
core-call-leave-voice-channel-first = Keluar dari kanal suara terlebih dahulu
core-call-already-call = Sudah dalam panggilan
core-call-no-incoming-call-accept = Tidak ada panggilan masuk untuk diterima
core-call-no-call = Tidak ada panggilan
core-call-they-cannot-receive-video = Mereka tidak dapat menerima video
core-call-screen-recording-off-vector = Perekaman layar dimatikan untuk Vector di Pengaturan Sistem

## Kanal suara di komunitas.

core-voice-not-call = Tidak dalam panggilan ini
core-voice-unavailable = Suara tidak tersedia: { $error }
core-voice-end-call-first = Akhiri panggilanmu terlebih dahulu
core-voice-channel = Itu bukan kanal suara
core-voice-channel-key-hasn-arrived = Kunci kanal ini belum tiba
core-voice-connect-channel = Kamu tidak dapat terhubung ke kanal ini
core-voice-share-video-channel = Kamu tidak dapat membagikan video di kanal ini
core-voice-not-in-that-call = Tidak dalam panggilan itu
core-voice-moderator-muted-call = Moderator membisukanmu dalam panggilan ini
core-voice-moderator-deafened-call = Moderator mematikan suara masukmu dalam panggilan ini
core-voice-video-ready-call-yet = Video belum siap dalam panggilan ini
core-voice-they-share-video-here = Mereka tidak dapat membagikan video di sini
core-voice-no-such-channel = Kanal tidak ditemukan

## Kebijakan moderasi yang dapat dijadikan titik awal komunitas: nama, deskripsi, contoh, dan pengaturan.

core-preset-one-message = { $count ->
   *[other] { $count } kecocokan
} dalam satu pesan
core-preset-window = { $count ->
   *[other] { $count } kecocokan
} dalam rentang waktu
core-preset-trips = Aktif pada { $thresholds }.
core-preset-list-matched-whole-words = { $count ->
   *[other] { $count } kata
} dalam daftar, dicocokkan sebagai kata utuh kecuali kamu mengapitnya dengan *.
core-preset-link-domains = Domain tautan
core-preset-blocked-subdomains-included = { $count ->
   *[other] { $count } domain
} diblokir, termasuk subdomain.
core-preset-same-message-repeated = Pesan yang sama berulang
core-preset-one-account-posting-same = Satu akun memposting hal yang sama berulang kali dalam { $minutes ->
   *[other] { $minutes } menit
}. Huruf besar/kecil, tanda baca, dan angka diabaikan, jadi mengubahnya tidak membantu.
core-preset-one-account-posting-the-same-thing = Satu akun memposting hal yang sama berulang kali. Huruf besar/kecil, tanda baca, dan angka diabaikan, jadi mengubahnya tidak membantu.
core-preset-posting-too-fast = Memposting terlalu cepat
core-preset-one-account-messages-counted = Pesan satu akun dihitung dalam setiap rentang { $seconds ->
   *[other] { $seconds } detik
}, apa pun isinya.
core-preset-mass-tagging = Tag massal
core-preset-how-many-distinct-people = Berapa banyak orang BERBEDA yang disebut dalam satu pesan. Menandai orang yang sama berulang kali dihitung sekali.
core-preset-many-accounts-one-line = Banyak akun, satu kalimat
core-preset-more-separate-accounts-posting = { $count } akun terpisah atau lebih memposting kalimat yang sama pada saat yang sama. Ciri khas raid.
core-preset-join-flood = Lonjakan bergabung
core-preset-more-joins-within-minutes = { $count } atau lebih anggota bergabung dalam { $minutes ->
   *[other] { $minutes } menit
}.
core-preset-new-account = Akun baru
core-preset-joined-less-than-hours = Bergabung kurang dari { $hours ->
   *[other] { $hours } jam
} lalu.
core-preset-barely-posted = Hampir tidak pernah memposting
core-preset-posted-most = Memposting paling banyak { $count ->
   *[other] { $count } pesan
}.
core-preset-someone-posts-word-from = Seseorang memposting kata dari daftarmu.
core-preset-words-catch = Kata yang dijaring
core-preset-one-per-line-use = Satu per baris. Gunakan *kata* untuk mencocokkan di dalam kata yang lebih panjang.
core-preset-someone-posts-link-domain = Seseorang memposting tautan ke domain dalam daftarmu.
core-preset-domains-block = Domain yang diblokir
core-preset-one-per-line-matches = Satu per baris. Mencocokkan domain dan subdomainnya.
core-preset-one-account-posting-same-thing-over-over = Satu akun memposting hal yang sama berulang kali dalam setengah jam. Huruf besar/kecil, tanda baca, dan angka diabaikan, jadi mengubahnya tidak membantu.
core-preset-one-message-naming-crowd = Satu pesan yang menyebut banyak orang sekaligus. Yang dihitung adalah orang yang berbeda, jadi dua puluh ping ke satu orang tetap satu orang — mengganggu, tetapi bukan raid.
core-preset-one-account-posting-faster = Satu akun memposting lebih cepat daripada kecepatan mengetik wajar, apa pun isinya. Menjaring spammer yang sedikit mengubah teksnya agar tampak berbeda setiap kali.
core-preset-over-how-many-seconds = Dalam berapa detik
core-preset-span-counts-within-10 = Rentang waktu penghitungan. 10 menjaring lonjakan singkat; 60 menjaring banjir yang berkelanjutan.
core-preset-separate-accounts-posting-same = Akun-akun terpisah memposting kalimat yang sama pada saat yang sama. Ciri khas raid.
core-preset-vector-defaults = Bawaan Vector
core-preset-raid-detection-running-here = Deteksi raid, sudah berjalan di sini. Buka untuk membaca setiap aturan, atau simpan versimu sendiri.
core-preset-swarm-fresh-accounts-posting = Sekawanan akun baru memposting satu kalimat
core-preset-built-anti-raid-policy = Kebijakan Anti-Raid Bawaan: mendeteksi raid secara proaktif dan memberimu peringatan beserta daftar tersangka untuk ditangani dengan cepat.
core-preset-what-these-rules-do = Fungsi aturan-aturan ini
core-preset-every-rule-runs-here = Setiap aturan yang berjalan di sini, berurutan.
core-preset-how-much-takes-trip = Seberapa banyak yang memicu suatu aturan, dan seberapa yakin hasilnya.
core-preset-scam-links = Tautan Penipuan
core-preset-blocks-link-shorteners-redirectors = Memblokir pemendek tautan dan pengalih yang dipakai untuk menyembunyikan penipuan.
core-preset-claim-airdrop-bit-ly = Klaim airdrop-mu di bit.ly/…
core-preset-only-catches-shorteners-bundled = Hanya menjaring pemendek dalam daftar bawaan, ditambah domain apa pun yang kamu tambahkan.
core-preset-also-block-these-domains = Blokir juga domain ini
core-preset-one-per-line-bundled = Satu per baris. Daftar pemendek bawaan selalu disertakan.
core-preset-never-flag-these-domains = Jangan pernah tandai domain ini
core-preset-own-links-docs-anything = Tautanmu sendiri, dokumen, apa pun yang kamu percayai.
core-preset-no-spam = Anti Spam
core-preset-same-message-over-over = Pesan yang sama berulang kali, dari satu akun atau banyak akun.
core-preset-same-pitch-twelve-times = Promosi yang sama, dua belas kali
core-preset-counts-shapes-not-words = Menghitung pola, bukan kata: mengubah huruf besar/kecil, tanda baca, atau angka tidak membantu spammer.
core-preset-word-filter = Filter Kata
core-preset-any-list-words-choose = Daftar kata apa pun yang kamu pilih, dengan pengecualian per kanal.
core-preset-spoilers-slurs-scam-phrase = Spoiler, hinaan, atau frasa penipuan
core-preset-whole-words-default-filtering = Kata utuh secara bawaan, jadi memfilter "art" tidak mengenai "start".
core-preset-allowed-these-channels = Diizinkan di kanal ini
core-preset-filter-ignores-these-channels = Filter mengabaikan kanal-kanal ini sepenuhnya.
core-preset-mass-tagging-name = Tag Massal
core-preset-one-message-names-crowd = Satu pesan yang menyebut banyak orang, bukan satu orang.
core-preset-post-tagging-twelve-people = Postingan yang menandai dua belas orang sekaligus
core-preset-counts-distinct-people-per = Menghitung orang yang berbeda per pesan: ping ke satu orang dua puluh kali dihitung satu, karena memang begitu.
core-preset-announcement-channels-where-tagging = Kanal pengumuman yang memang bertujuan menandai semua orang.
core-preset-rate-limit = Batas Laju
core-preset-too-many-messages-too = Terlalu banyak pesan terlalu cepat dari satu akun, apa pun isinya.
core-preset-twelve-messages-ten-seconds = Dua belas pesan dalam sepuluh detik
core-preset-counts-messages-not-content = Menghitung pesan, bukan isi: pengetik cepat di kanal yang ramai bisa memicunya, jadi pratinjau sebelum mengaktifkan.
core-preset-start-from-scratch = Mulai dari nol
core-preset-empty-policy-name-add = Kebijakan kosong. Beri nama, tambahkan aturan yang kamu mau, pratinjau sebelum apa pun berjalan.
core-preset-whatever-community-actually-needs = Apa pun yang benar-benar dibutuhkan komunitas ini
core-preset-policy-no-rules-catches = Kebijakan tanpa aturan tidak menjaring apa pun, dan pratinjau akan memberitahumu.
core-preset-policy-name = Nama kebijakan
core-preset-what-will-see-list = Yang akan kamu lihat di daftar.
core-preset-add-many-like-any = Tambahkan sebanyak yang kamu mau. Salah satunya saja sudah cukup untuk menjatuhkan vonis.
core-preset-these-channels-ignored-entirely = Kanal-kanal ini diabaikan sepenuhnya.
core-preset-new-policy = Kebijakan baru
core-preset-words = Kata
core-preset-patterns = Pola
core-preset-rules = Aturan
core-preset-expressions = { $count ->
   *[other] { $count } ekspresi
} dicocokkan dengan setiap pesan.
core-preset-hits = { $count ->
   *[other] { $count } kecocokan
}
core-preset-then = { $first }, lalu { $next }

## Alasan kebijakan moderasi menandai seorang anggota, dalam pratinjaunya.

core-policy-posted-same-message-other = Memposting pesan yang sama dengan { $count } { $count ->
   *[other] anggota lain
} — “{ $quoted }”
core-policy-joined-burst = Bergabung dalam lonjakan { $count }
core-policy-barely-posted = Hampir tidak pernah memposting
core-policy-repeated-one-message-times = Mengulang satu pesan { $count ->
   *[other] { $count } kali
}
core-policy-posted-flagged-link = Memposting { $count ->
   *[other] { $count } tautan yang ditandai
}
core-policy-posted-flagged-link-s = Memposting { $count ->
   *[other] { $count } tautan yang ditandai
}: { $domains }
core-policy-used-time = Menggunakan { $name } { $count ->
   *[other] ({ $count } kali)
}
core-policy-matched-rule = Cocok dengan aturan { $rule }
core-policy-long-standing-member = Anggota lama
core-policy-sent-messages = Mengirim { $count ->
   *[other] { $count } pesan
} dalam { $seconds } dtk

## Alasan pemeriksaan raid mencurigai atau membebaskan seorang anggota.

core-raid-community-owner = Pemilik komunitas
core-raid-holds-role = Memiliki peran
core-raid-posted-same-message-other = Memposting pesan yang sama dengan { $count } { $count ->
   *[other] anggota lain
}
core-raid-joined-last-24h = Bergabung dalam 24 jam terakhir
core-raid-never-posted = Belum pernah memposting
core-raid-only-message = Hanya { $count ->
   *[other] { $count } pesan
}
core-raid-repeats-one-message = Mengulang satu pesan
core-raid-long-standing-active-member = Anggota lama yang aktif
core-raid-varied-conversation-history = Riwayat percakapan yang beragam

## Komunitas: izin, peran, kanal, undangan, dan moderasi.

core-community-svg-supported-community-icons = SVG tidak didukung untuk ikon atau banner komunitas
core-community-relay-stopped-answering = Relay berhenti menjawab
core-community-still-connecting-wait-moment = { $network } masih menghubungkan. Tunggu sebentar lalu coba lagi.
core-community-none-community-relays-reachable = Tidak ada relay komunitas ini yang dapat dijangkau lewat { $network }.
core-community-no-relay-accepted-event = Tidak ada relay yang menerima event
core-community-no-relay-accepted-the-event-within = Tidak ada relay yang menerima event dalam { $seconds } dtk
core-community-only-community-staff-hold = Hanya staf komunitas yang memegang kunci tulis komunitas ini; minta admin mengirim ulang promosimu
core-community-already-invite-link-labeled = Kamu sudah memiliki tautan undangan berlabel “{ $label }”. Pilih label lain.
core-community-needs-permission = { $action } memerlukan izin { $permission }
core-community-category-needs-name = Kategori memerlukan nama
core-community-holds-most-categories = Satu komunitas maksimal memiliki { $max } kategori
core-community-no-room-another-category = Tidak ada ruang untuk kategori lain
core-community-no-room-between-those = Tidak ada ruang di antara kategori tersebut
core-community-no-room-between-those-channels = Tidak ada ruang di antara kanal tersebut
core-community-category-sets-own-permissions = Kategori ini memiliki izin sendiri, jadi kanal di dalamnya memerlukan Kelola Peran untuk mengubahnya
core-community-duplicate-private-channel-read = Kamu tidak dapat menggandakan kanal privat yang tidak dapat kamu baca
core-community-channel-permissions-set-above = Kanal ini memiliki izin yang ditetapkan di atas perananmu, jadi hanya yang berperan lebih tinggi yang dapat menggandakannya
core-community-channel-made-but-not = Kanal berhasil dibuat, tetapi tidak semuanya tersalin: { $error }
core-community-no-room-order-these = Tidak ada ruang untuk mengurutkan ini
core-community-making-channel-private-needs = Menjadikan kanal privat mengharuskan komunitas menggunakan peran baru
core-community-only-edit-private-channel = Kamu hanya dapat mengedit kanal privat yang dapat kamu baca
core-community-channel-public-every-member = Kanal ini publik: setiap anggota sudah dapat membacanya
core-community-channel-is-public-every-member-already = Kanal ini publik — setiap anggota sudah dapat membacanya
core-community-not-authorized-manage-channel = Tidak berwenang mengelola akses kanal ini
core-community-channel-no-permission-less = Kanal ini tidak memiliki peran akses tanpa izin untuk diberikan
core-community-channel-public-there-no = Kanal ini publik — tidak ada akses untuk dicabut
core-community-owner-supreme-cannot-removed = Pemilik adalah yang tertinggi dan tidak dapat dihapus
core-community-channel-access-role-not = Peran akses kanal ini belum terlipat — coba lagi setelah control plane menyajikannya
core-community-we-hold-no-key = Kami tidak memegang kunci kanal ini, jadi tidak dapat memutarnya
core-community-roster-read-whole-no = Daftar anggota tidak dapat dibaca utuh, jadi belum ada kanal yang diputar kuncinya
core-community-the-roster-couldn-t-be-read = Daftar anggota tidak dapat dibaca utuh, jadi belum ada kanal yang diputar kuncinya; mencoba lagi pada sinkronisasi berikutnya
core-community-too-many-invite-links = Terlalu banyak tautan undangan untuk disinkronkan: cabut beberapa, atau biarkan kedaluwarsa, terlebih dahulu
core-community-private-channel-key-not = Kunci kanal privat ini belum tiba
core-community-copy-invite-list-read = Salinan daftar undanganmu tidak dapat dibaca, jadi tidak ditimpa: { $error }
core-community-channel-pins-sealed-under = Sematan kanal ini disegel dengan kunci yang tidak kamu miliki; menyematkan akan menghapusnya
core-community-channel-already-holds-pins = Kanal ini sudah memiliki { $max } sematan; lepas satu terlebih dahulu
core-community-message-not-found-device = Pesan tidak ditemukan di riwayat perangkat ini
core-community-message-wrap-no-longer = Wrap pesan ini tidak lagi disajikan oleh relay komunitas ini
core-community-message-from-key-epoch = Pesan itu berasal dari epoch kunci yang tidak lagi dimiliki perangkat ini
core-community-message-seal-form-cannot = Bentuk segel pesan ini tidak dapat disematkan
core-community-message-proof-did-not = Bukti pesan ini tidak lolos verifikasi
core-community-message-from-root-epoch = Pesan itu berasal dari epoch root yang tidak lagi dimiliki perangkat ini
core-community-no-invite-list-found = Daftar undangan untuk dicabut tidak ditemukan
core-community-control-plane-read-whole = Control Plane tidak dapat dibaca utuh
core-community-invite-expired = Undangan ini telah kedaluwarsa
core-community-invite-link-been-revoked = Tautan undangan ini telah dicabut
core-community-invite-bundle-not-found = Paket undangan tidak ditemukan di relay
core-community-timed-out-here-until = Kamu terkena timeout di sini hingga { $time }
core-community-not-authorized-kick-member = Tidak berwenang mengeluarkan anggota ini
core-community-only-time-out-members = Kamu hanya dapat memberi timeout kepada anggota di bawahmu, dengan Timeout Anggota
core-community-nickname-hold-line-breaks = Nama panggilan tidak boleh berisi pemisah baris atau karakter kontrol
core-community-nickname-most-characters = Nama panggilan maksimal { $max } karakter
core-community-change-nickname-here = Kamu tidak dapat mengubah nama panggilanmu di sini
core-community-only-change-nicknames-members = Kamu hanya dapat mengubah nama panggilan anggota di bawahmu, dengan Kelola Nama Panggilan
core-community-do-not-outrank-member = Kamu tidak memiliki peringkat lebih tinggi dari anggota ini
core-community-rescuing-stranded-members-requires = Menyelamatkan anggota yang terdampar memerlukan wewenang rotasi (pemilik atau BAN)
core-community-rescue-requires-split-community = Penyelamatan memerlukan komunitas terpisah (tanpa control pk)
core-community-dissolved-accepts-no-new = Komunitas ini telah dibubarkan — tidak menerima tindakan moderasi baru
core-community-hide-message-channel = Kamu tidak dapat menyembunyikan pesan itu di kanal ini
core-community-only-owner-dissolve-community = Hanya pemilik yang dapat membubarkan komunitas
core-community-been-dissolved-cannot-founded = Komunitas ini telah dibubarkan; tidak dapat didirikan ulang
core-community-founding-requires-ban-permission = Mendirikan ulang memerlukan izin BAN dan peringkat di atas setiap anggota yang dihapus
core-community-control-plane-too-deep = Control plane komunitas terlalu dalam untuk dibaca seluruhnya saat ini; pendirian ulang dihentikan agar tidak ada anggota yang tertinggal.
core-community-do-member = Kamu tidak dapat melakukan itu pada anggota ini
core-community-move-them-voice-channel = Pindahkan mereka ke kanal suara
core-community-banned-from-community = Kamu diblokir dari komunitas ini
core-community-fragment-would-not-open = Sebuah fragmen tidak dapat dibuka, dan mungkin itu salinan terbaru — penulisan ditolak
core-community-no-relay-we-write = Tidak ada relay tempat kami menulis yang menjawab pembacaan
core-community-hold-fragments-refusing-rewrite = Memegang { $count } dari { $total } fragmen — menolak menulis ulang kumpulan yang belum kami baca sepenuhnya
core-community-tombstone-published-but-relays = Tombstone telah dipublikasikan tetapi tidak ada di relay
core-community-admin-rights-synced-device = Hak adminmu belum tersinkron di perangkat ini — buka ulang komunitas lalu coba lagi
core-community-founded-mid-action-epoch = Komunitas didirikan ulang di tengah tindakan (epoch { $old } -> { $new }); coba lagi
core-community-hold-community-staff-write = Kamu tidak memegang kunci tulis staf komunitas ini, jadi belum dapat mempromosikan ke staf
core-community-held-staff-write-key = Kunci tulis staf komunitas ini yang tersimpan rusak; sinkronkan ulang sebelum mempromosikan
core-community-only-community-owner-grant = Hanya pemilik komunitas yang dapat memberikan @admin
core-community-only-community-owner-revoke = Hanya pemilik komunitas yang dapat mencabut @admin
core-community-managing-roles-needs-manage = Mengelola peran memerlukan izin Kelola Peran
core-community-role-current-state-could = Status terkini peran ini tidak dapat diambil; coba lagi setelah relay menyajikan control plane
core-community-holds-most-roles = Satu komunitas maksimal memiliki { $max } peran
core-community-there-no-room-beneath = Tidak ada ruang di bawah perananmu untuk peran baru; urutkan ulang peran terlebih dahulu
core-community-give-role-permissions-hold = Kamu tidak dapat memberi peran izin yang tidak kamu miliki
core-community-only-edit-roles-beneath = Kamu hanya dapat mengedit peran di bawah perananmu
core-community-role-channel-changed-once = Kanal suatu peran tidak dapat diubah setelah dibuat
core-community-move-permissions-hold = Kamu tidak dapat memindahkan "{ $role }": peran itu memiliki izin yang tidak kamu miliki
core-community-still-uses-legacy-roster = Komunitas ini masih menggunakan daftar anggota lama
core-community-roles-read-try-again = Peran komunitas tidak dapat dibaca; coba lagi
core-community-no-room-left-bottom = Tidak ada ruang tersisa di bagian bawah; urutkan ulang peran terlebih dahulu
core-community-only-move-roles-beneath = Kamu hanya dapat memindahkan peran di bawah perananmu, ke posisi di bawah perananmu
core-community-no-room-between-those-roles-move = Tidak ada ruang di antara peran tersebut; pindahkan peran di sebelahnya terlebih dahulu
core-community-moving-there-would-take = Memindahkan "{ $role }" ke sana akan mencabutnya dari anggota yang tidak dapat kamu beri peran itu
core-community-only-delete-roles-beneath = Kamu hanya dapat menghapus peran di bawah perananmu
core-community-give-everyone-permissions-hold = Kamu tidak dapat memberi semua orang izin yang tidak kamu miliki
core-community-only-channel-permissions-set = Hanya izin kanal yang dapat diatur per kanal
core-community-no-such-channel-category = Kanal atau kategori tidak ditemukan
core-community-owner-holds-every-permission = Pemilik memegang setiap izin di mana pun
core-community-only-set-permissions-hold = Kamu hanya dapat mengatur izin yang kamu miliki, untuk peran dan anggota di bawahmu
core-community-syncing-swaps-permissions-set = Sinkronisasi menukar izin yang tidak dapat kamu atur; minta orang yang bisa
core-community-change-who-see-private = Kamu tidak dapat mengubah siapa yang dapat melihat kanal privat ini: kamu sendiri tidak memiliki akses ke sana.
core-community-device-hold-channel-key = Perangkat ini tidak memegang kunci kanal itu
core-community-active-signer-account = Penanda tangan aktif bukan akun ini
core-community-roster-read-whole-no-key-delivered = Daftar anggota tidak dapat dibaca utuh; tidak ada kunci yang dikirim
core-community-only-owner-moves-community = Hanya pemilik yang dapat memindahkan komunitas ke peran baru
core-community-already-uses-new-roles = Komunitas ini sudah menggunakan peran baru
core-community-moves-new-roles-most = Komunitas hanya dapat pindah ke peran baru dengan maksimal { $max } kanal
core-community-too-many-roles-carry = Terlalu banyak peran untuk dipindahkan
core-community-the-control-plane-couldn-t-be = Control plane tidak dapat dibaca utuh; tidak ada yang diubah
core-community-member-holds-permissions-their = Anggota ini memiliki izin yang tidak kamu miliki, jadi keputusan mereka tidak dapat dipertahankan; minta orang yang memilikinya
core-community-member-decided-more-than = Anggota ini memutuskan lebih banyak dari yang dapat ditampung satu catatan; tidak ada yang diubah
core-community-member-earlier-record-being = Catatan sebelumnya milik anggota ini tidak disajikan; tidak ada yang diubah, coba lagi sebentar lagi
core-community-only-owner-sets-owner = Hanya pemilik yang dapat mengatur peran pemilik
core-community-owner-holds-roles-only = Pemilik hanya memegang peran pada peran baru
core-community-only-change-roles-members = Kamu hanya dapat mengubah peran anggota di bawahmu
core-community-grant-beneath-own-role = Kamu tidak dapat memberikan "{ $role }": peran itu tidak berada di bawah perananmu
core-community-remove-beneath-own-role = Kamu tidak dapat mencabut "{ $role }": peran itu tidak berada di bawah perananmu
core-community-member-holds-most-roles = Satu anggota maksimal memiliki { $max } peran
core-community-give-opens-access-someone = Kamu tidak dapat memberikan { $what }: ini membuka { $channels } yang tidak dapat kamu akses. Orang yang memiliki akses harus melakukannya, atau dapatkan akses terlebih dahulu.
core-community-member-current-grant-could = Pemberian peran terkini anggota ini tidak dapat diambil; coba lagi setelah relay menyajikan control plane
core-community-editing-banlist-needs-ban = Mengedit daftar blokir memerlukan izin BAN
core-community-you-do-not-outrank-a-member = Kamu tidak memiliki peringkat lebih tinggi dari anggota yang menjadi target blokir ini
core-community-private-channel-details-sealed = Detail kanal privat ini disegel dengan kunci yang tidak dimiliki perangkat ini
core-community-history-read-full-try = Riwayat komunitas ini tidak dapat dibaca seluruhnya; coba lagi sebentar lagi

## Memindahkan komunitas ke relay baru, langkah demi langkah.

core-move-relay-address = { $address } bukan alamat relay
core-move-community-needs-least-one = Komunitas memerlukan setidaknya satu relay
core-move-community-lists-most-relays = Satu komunitas maksimal mencantumkan { $max } relay
core-move-answer = { $relay } tidak menjawab
core-move-account-changed-during-move = Akun berganti selama pemindahan
core-move-accept-which-concord-community = { $relay } tidak menerima { $what }, yang dibutuhkan komunitas Concord, jadi tidak ada yang diubah. Katanya: { $error }
core-move-rate-limiting-check-relay = Relay membatasi laju pemeriksaan, dan relay yang membuang data yang diterimanya saat sibuk akan menghilangkan postingan komunitas ini ketika ramai.
core-move-said-saved-test-but = { $relay } mengatakan telah menyimpan { $what } uji tetapi tidak menyajikannya kembali, jadi tidak ada yang diubah.{ $load }
core-move-only-reached-over-device = { $relay } hanya dapat dijangkau lewat { $kind }, dan perangkat ini tidak sedang menggunakan { $kind }, jadi tidak dapat diperiksa dan tidak ada yang diubah.
core-move-checking = Memeriksa { $relay }
core-move-checking-relays = Memeriksa { $count ->
   *[other] { $count } relay
}
core-move-copying-message-history-far = Menyalin riwayat pesan ({ $count } sejauh ini)
core-move-refused-some-message-history = { $relay } menolak sebagian riwayat pesan ({ $error })
core-move-catching-up-anything-posted = Menyusul apa pun yang diposting sementara itu
core-move-channel-histories-read-whole = { $count ->
   *[other] { $count } riwayat kanal
} tidak dapat dibaca utuh dari relay lama, jadi sebagian postingan lama mungkin tidak ada di relay baru
core-move-reading-community-from-relays = Membaca komunitas dari relay-nya
core-move-none-relays-could-read = Tidak ada relay-nya yang dapat dibaca
core-move-read-end = { $relay } tidak dapat dibaca sampai akhir
core-move-read-whole = Tidak dapat dibaca utuh
core-move-community-rules-read-full = Aturan komunitas ini tidak dapat dibaca seluruhnya ({ $error }), jadi tidak ada yang diubah.
core-move-parts-community-history-read = { $count ->
   *[other] { $count } bagian
} riwayat komunitas tidak dapat dibaca utuh dari relay lamanya
core-move-copying-community-structure = Menyalin struktur komunitas
core-move-accept-all-community-events = { $relay } tidak menerima semua event komunitas, jadi tidak ada yang diubah. Katanya: { $error }
core-move-confirming-holds = Memastikan { $relay } menyimpannya
core-move-accepted-community-events-but = { $relay } menerima event komunitas tetapi tidak menyajikan semuanya kembali, jadi tidak ada yang diubah.
core-move-announcing-move = Mengumumkan pemindahan
core-move-community-no-longer-held = Komunitas ini tidak lagi dipegang
core-move-community-relays-changed-while = Relay komunitas berubah selama pemindahan ini, jadi tidak ada yang diumumkan; coba lagi
core-move-none-current-relays-took = Tidak ada relay saat ini yang menerima pengumuman, jadi anggota tidak dapat mengetahui pemindahan dan tidak ada yang diubah ({ $error })
core-move-take-announcement = { $relay } tidak menerima pengumuman ({ $error })
core-move-updating-community-list = Memperbarui daftar komunitasmu

## Memposting di kanal komunitas.

core-channel-join-calls-channel = Kamu tidak dapat bergabung dalam panggilan di kanal ini
core-channel-only-channel-writers-post = Hanya penulis kanal ini yang dapat memposting di sini

## Membuka kunci dan mengenkripsi datamu.

core-crypto-account-changed-before-write = Akun berganti sebelum penulisan ini; kuncinya tidak lagi terbuka
core-crypto-decryption-failed-wrong-key = Dekripsi gagal (kunci salah atau data rusak)
core-crypto-account-key-derivation-from = Derivasi kunci akun ini berasal dari Vector yang lebih baru; perbarui untuk membukanya
core-crypto-account-key-derivation-record = Catatan derivasi kunci akun ini rusak
core-crypto-account-encryption-changed-while = Enkripsi akun ini berubah saat membuka kunci; masukkan PIN-mu lagi
core-crypto-incorrect-password = Kata sandi salah
core-crypto-encryption-failed = Enkripsi gagal: { $error }
core-crypto-file-too-large-encrypt = File terlalu besar untuk dienkripsi sebagai satu lampiran (lebih dari 64 GiB)
core-crypto-refusing-download-name-outside = Menolak nama unduhan di luar folder unduhan
core-crypto-file-changed-while-being = File berubah saat sedang dikirim. Lampirkan lagi untuk mengirimnya.

## Menghapus pesan.

core-delete-account-changed-before-deletion = Akun berganti sebelum penghapusan ditandatangani

## Paket emoji.

core-emoji-pack-not-found-any = Paket tidak ditemukan di relay mana pun
core-emoji-equip-most-packs-remove = Kamu dapat memasang maksimal { $max } paket. Hapus satu untuk menambah yang lain.
core-emoji-pack-hold-most-emojis = Satu paket maksimal berisi { $max } emoji.
core-emoji-cannot-delete-pack-own = Tidak dapat menghapus paket yang bukan milikmu
core-emoji-account-swapped-during-reorder = Akun berganti saat mengurutkan ulang — dibatalkan

## Mengirim pesan dan file.

core-send-too-large-send-once = Terlalu besar untuk dikirim: { $size } setelah dienkripsi, relay menerima maksimal 64 KB
core-send-read-file = Tidak dapat membaca file: { $error }
core-send-upload-failed = Unggahan gagal:
core-send-upload-failed-error = Unggahan gagal: { $error }
core-send-no-relay-accepted-message = Tidak ada relay yang menerima pesan.
core-send-failed-send-dm-after = Gagal mengirim pesan langsung setelah { $max } percobaan (tidak ada relay yang menerima gift-wrap)
core-send-invalid-npub = npub tidak valid: { $error }

## I2P: router, jembatan SAM, dan outproxy.

core-i2p-service-port-i2p-sam = Layanan di port { $port } bukan jembatan SAM I2P.
core-i2p-sam-port = SAM { $version } di port { $port }
core-i2p-not-answering = Tidak menjawab
core-i2p-building = Membangun… { $seconds } dtk
core-i2p-off-i2p-only = Mati (Hanya-I2P)
core-i2p-no-outproxy-answering = Tidak ada outproxy yang menjawab
core-i2p-through = Melalui { $name }
core-i2p-not-used-yet = Belum digunakan
core-i2p-reach-i2p-router-127 = Tidak dapat menjangkau router I2P-mu di 127.0.0.1:{ $port }.
core-i2p-router-open-session = Routermu tidak dapat membuka sesi: { $error }
core-i2p-lost-i2p-session-reconnecting = Sesi I2P terputus. Menghubungkan kembali.
core-i2p-refused-port = Port { $port } ditolak ({ $code })
core-i2p-busy = Sibuk ({ $code })
core-i2p-router-closed-session = Router menutup sesi
core-i2p-router-closed-connection = Router menutup koneksi
core-i2p-no-router-answered-port = Tidak ada router yang menjawab di port { $port }
core-i2p-found-router-sam = Router ditemukan. SAM { $version }.
core-i2p-no-router-answered-on-this-port = Tidak ada router yang menjawab di port ini.
core-i2p-port-sam-bridge = Port ini bukan jembatan SAM.
core-i2p-router-asks-sam-username = Routermu meminta nama pengguna dan kata sandi SAM.
core-i2p-router-turned-down-sam = Routermu menolak nama pengguna atau kata sandi SAM.
core-i2p-router-sam-too-old = SAM router-mu terlalu lama. Vector memerlukan 3.2 atau lebih baru.
core-i2p-router-speaks-sam-vector = Routermu menggunakan SAM { $version }. Vector memerlukan 3.2 atau lebih baru.
core-i2p-looking = Mencari…
core-i2p-tunnels = Tunnel
core-i2p-ready = Siap
core-i2p-waiting = Menunggu…

## Menyiapkan gambar untuk dikirim.

core-image-svg-images-supported-use = Gambar SVG tidak didukung; gunakan PNG, JPEG, GIF, atau WebP
core-image-not-image-vector-read = Bukan gambar yang dapat dibaca Vector (PNG, JPEG, GIF, atau WebP)
core-image-read-strip-metadata = { $format } ini tidak dapat dibaca untuk menghapus metadatanya
core-image-x-too-many-pixels = Gambar ini berukuran { $width }x{ $height }: terlalu banyak piksel untuk dienkode ulang
core-image-brought-under-kb = Gambar ini tidak dapat dikecilkan hingga di bawah { $size } KB
core-image-gif-declares-x-canvas = GIF ini menyatakan kanvas { $width }x{ $height }; maksimal 4096x4096

## Mencari tujuan pengiriman pesan langsung.

core-inbox-i2p-only-their-inbox = Hanya-I2P aktif, jadi relay kotak masuk mereka nonaktif.
core-inbox-their-inbox-relays-only = Relay kotak masuk mereka hanya dapat dijangkau lewat { $network }.
core-inbox-none-their-inbox-relays = Tidak ada relay kotak masuk mereka yang dapat dijangkau di jaringan ini.
core-inbox-i2p-only-vector-find = Hanya-I2P aktif, jadi Vector tidak dapat menemukan relay kotak masuk mereka.
core-inbox-vector-find-their-inbox = Vector tidak dapat menemukan relay kotak masuk mereka di jaringan ini.

## Komunitas, file, dan pesan.

core-app-dms-no-per-message = Pesan langsung tidak memiliki masa berlaku per pesan
core-app-only-own-author-withdraw = Hanya penulisnya sendiri yang dapat menarik reaksi
core-app-empty-image-file = File gambar kosong
core-app-no-blossom-servers-configured = Tidak ada server Blossom yang dikonfigurasi
core-app-not-vector-invite-link = Bukan tautan undangan Vector
core-app-community-been-dissolved-invite = Komunitas ini telah dibubarkan — undangan dihapus
core-app-npub-hex-pubkey = { $bot } bukan npub atau pubkey hex
core-app-empty-file = File kosong
core-app-community-been-dissolved = Komunitas ini telah dibubarkan
core-app-reacted-message-not-found = Pesan yang direaksi tidak ditemukan
core-app-message-not-found-already = Pesan tidak ditemukan (sudah dihapus?)
core-app-no-such-channel-community = Kanal tidak ditemukan di komunitas ini
core-app-private-channel-no-key = Kanal privat ini belum memiliki kunci (menunggu pengiriman kunci baru)
core-app-moderation-tools-require-concord = Alat moderasi memerlukan komunitas Concord v2
core-app-policies-require-concord-v2 = Kebijakan memerlukan komunitas Concord v2
core-app-policy-exceeds-maximum-document = Kebijakan melebihi ukuran dokumen maksimum
core-app-none-relays-answered = Tidak ada relay-mu yang menjawab
core-app-founding-requires-concord-v2 = Mendirikan ulang memerlukan komunitas Concord v2
core-app-kicking-requires-concord-v2 = Mengeluarkan anggota memerlukan komunitas Concord v2
core-app-pins-only-available-concord = Sematan hanya tersedia di komunitas Concord v2
core-app-message-not-pinned = Pesan itu tidak disematkan
core-app-pin-carries-no-attachment = Sematan ini tidak memiliki lampiran
core-app-roles-need-concord-v2 = Peran memerlukan komunitas Concord v2
core-app-new-roles-channel-access = Pada peran baru, akses kanal diatur di kanal
core-app-needs-concord-v2-community = Ini memerlukan komunitas Concord v2
core-app-rescuing-requires-concord-v2 = Penyelamatan memerlukan komunitas Concord v2
core-app-community-image-url-refused = URL gambar komunitas ditolak: { $error }
core-app-community-image-too-large = Gambar komunitas terlalu besar
core-app-community-image-failed-integrity = Gambar komunitas gagal pemeriksaan integritas
core-app-relay-address = { $relay } bukan alamat relay
core-app-voice-relay-https-address = { $relay }: relay suara adalah alamat https://
core-app-most-voice-relays = Maksimal { $max } relay suara
core-app-join-leave-messages-go = Pesan bergabung dan keluar masuk ke kanal obrolan
core-app-new-members-start-public = Anggota baru memulai di kanal teks atau forum publik
core-app-send-uncompressed-share = { $error }; kirim tanpa kompresi untuk membagikannya apa adanya
core-app-invalid-nsec = nsec tidak valid: { $error }

## File yang disimpan di perangkat ini.

core-media-file-changed-while-being = File berubah saat sedang dipindahkan masuk
core-media-keep-file = Tidak dapat menyimpan file: { $error }

## Alamat web yang menolak dikunjungi Vector.

core-net-only-http-urls-allowed = Hanya URL HTTP(S) yang diizinkan
core-net-private-internal-ip-addresses = Alamat IP privat/internal tidak diizinkan
core-net-local-hostnames-not-allowed = Nama host lokal tidak diizinkan
core-net-vector-open-local-proxy = Vector tidak dapat membuka proxy lokalnya.
core-net-network-changed = Jaringan berubah.

## Pratinjau postingan Nostr dalam pesan.

core-embed-not-post-article-video = Bukan referensi postingan, artikel, atau video
core-embed-not-found-any-relay = Tidak ditemukan di relay mana pun
core-embed-repost-say-what-reposted = Repost ini tidak menyebutkan apa yang diposting ulang
core-embed-reposted-post-wasn-found = Postingan yang diposting ulang tidak ditemukan
core-embed-unsupported-nostr-event-kind = Event Nostr tidak didukung (kind { $kind })

## Notifikasi saat pratinjau pesan disembunyikan.

core-notify-sent-message = Mengirim pesan
core-notify-sent-you-a-message = Mengirimimu pesan
core-notify-new-message = Pesan baru
core-notify-received-message = Kamu menerima pesan

## Obrolan yang disematkan.

core-pins-pin-up-chats-unpin = Kamu dapat menyematkan hingga { $max } obrolan — lepas sematan satu terlebih dahulu
core-pins-chat-not-pinned = Obrolan itu tidak disematkan

## Profilmu.

core-profile-relays-one-vector-read = Profilmu di relay bukan yang dapat dibaca Vector, jadi dibiarkan apa adanya
core-profile-find-profile-relays = Tidak dapat menemukan profilmu di relay-mu
core-profile-read-profile-from-relays = Tidak dapat membaca profilmu dari relay-mu

## Rail komunitas dan foldernya.

core-rail-arranged-newer-version-vector = Rail ini diatur oleh Vector versi yang lebih baru
core-rail-holds-most-folders = Satu rail maksimal berisi { $max } folder
core-rail-no-such-folder = Folder tidak ditemukan
core-rail-no-such-row = Baris tidak ditemukan
core-rail-no-such-community = Komunitas tidak ditemukan

## Mengunduh file.

core-download-file-exceeds-maximum-download = File melebihi ukuran unduhan maksimum
core-download-cancelled = Unduhan dibatalkan
core-download-failed-prepare-download = Gagal menyiapkan unduhan
core-download-failed-save-download = Gagal menyimpan unduhan

## Pesan sementara.

core-expiry-message-already-expired = Pesan itu sudah kedaluwarsa

## Penanda tangan jarak jauh.

core-signer-network-changed-try-again = Jaringan berubah. Coba lagi.
core-signer-connected-yet = Penanda tanganmu belum terhubung.
core-signer-invalid-bunker-url = URL bunker tidak valid: { $error }

## Sematan menu mulai.

core-start-pinned = Itu tidak dapat disematkan
core-start-pins-were-arranged-newer = Sematanmu diatur oleh Vector yang lebih baru; perbarui untuk mengubahnya
core-start-holds-up-pins = Menu Mulai menampung hingga { $max } sematan

## Pengaturan yang disinkronkan antar perangkatmu.

core-sync-archive-full-chats = Arsip penuh ({ $max } obrolan)
core-sync-still-syncing-settings-try = Masih menyinkronkan pengaturanmu, coba lagi sebentar lagi
core-sync-list-full-would-no = Daftar ini penuh: tidak akan muat lagi dalam satu event

## Tor: menghubungkan, bridge, dan layanan onion.

core-tor-exit-timed-out-reaching = Exit Tor kehabisan waktu saat menjangkau server ini.
core-tor-timed-out-building-path = Tor kehabisan waktu saat membangun jalur. Coba lagi.
core-tor-server-refused-connection-from = Server ini menolak koneksi dari Tor.
core-tor-no-tor-exit-allows = Tidak ada exit Tor yang mengizinkan port ini.
core-tor-exit-find-server = Exit Tor tidak dapat menemukan server ini.
core-tor-exit-reach-server = Exit Tor tidak dapat menjangkau server ini.
core-tor-server-closed-connection = Server ini menutup koneksi.
core-tor-relays-busy-try-again = Relay Tor sibuk. Coba lagi.
core-tor-onion-service-found = Layanan onion ini tidak dapat ditemukan.
core-tor-onion-service-online-right = Layanan onion ini sedang tidak online.
core-tor-reach-onion-service = Tidak dapat menjangkau layanan onion ini.
core-tor-onion-service-answered-incorrectly = Layanan onion ini menjawab dengan tidak benar.
core-tor-onion-service-needs-key = Layanan onion ini memerlukan kunci yang tidak dimiliki Vector.
core-tor-onion-address-valid = Alamat onion itu tidak valid.
core-tor-reach-server = Tor tidak dapat menjangkau server ini.
core-tor-needs-data-directories = Tor memerlukan direktori datanya.
core-tor-timed-out-after = Tor kehabisan waktu setelah { $seconds } dtk.
core-tor-closed-connection = Tor menutup koneksi.
core-tor-program-port-tor = Program di port ini bukan Tor.
core-tor-refused-vector-connection = Tor menolak koneksi Vector.
core-tor-answered-incorrectly = Tor menjawab dengan tidak benar.
core-tor-exit-policy-refused-connection = Kebijakan exit Tor menolak koneksi ini.
core-tor-exit-reach-server-network = Exit Tor tidak dapat menjangkau jaringan server ini.
core-tor-onion-service-descriptor-invalid = Deskriptor layanan onion ini tidak valid.
core-tor-waiting-tor-port-open = Menunggu Tor di port { $port }. Buka Tor Browser atau jalankan tor.
core-tor-waiting-tor-open-tor = Menunggu Tor. Buka Tor Browser atau jalankan tor.
core-tor-vector-built-without-tor = Vector dibangun tanpa fitur `tor`.
core-tor-install-via-brew-install = Instal lewat `brew install obfs4proxy`.
core-tor-install-via-apt-install = Instal lewat `apt install obfs4proxy` (atau pengelola paket distro-mu).
core-tor-download-obfs4proxy-exe-from = Unduh `obfs4proxy.exe` dari torproject.org dan tambahkan ke PATH.
core-tor-obfs4-supported-android-yet = Obfs4 belum didukung di Android.
core-tor-install-obfs4proxy-platform-add = Instal `obfs4proxy` untuk platformmu dan tambahkan ke PATH.
core-tor-obfs4-bridges-configured-but = Bridge Obfs4 dikonfigurasi tetapi `obfs4proxy` (atau `lyrebird`) tidak ditemukan. { $hint }
core-tor-not-running = Tor tidak berjalan

## Memindahkan akunmu ke perangkat lain.

core-transfer-code-look-right-number = Kode itu tampaknya salah. Kode berupa angka dan tiga kata, seperti 7-orbit-lemon-stage.
core-transfer-one-code-words-check = "{ $word }" bukan salah satu kata kode. Periksa ejaannya.
core-transfer-account-no-key-device = Akun ini tidak memiliki kunci di perangkat ini untuk dipindahkan
core-transfer-newer-transfer-replaced-one = Transfer yang lebih baru menggantikan yang ini
core-transfer-no-transfer-running = Tidak ada transfer yang berjalan
core-transfer-codes-match-check-code = Kode tidak cocok. Periksa kode lalu coba lagi.
core-transfer-another-device-tried-use = Perangkat lain mencoba menggunakan kode ini, jadi transfer dihentikan. Mulai lagi dengan kode baru.
core-transfer-both-devices-signed-new = Kedua perangkat sudah masuk. Di perangkat baru, pilih Masuk dengan perangkat lain di layar masuk.
core-transfer-neither-device-signed-signed = Tidak ada perangkat yang masuk. Di perangkat yang sudah masuk, buka Pengaturan dan pilih Masuk di perangkat lain.
core-transfer-other-device-running-different = Perangkat lain menjalankan versi Vector yang berbeda. Perbarui keduanya lalu coba lagi.
core-transfer-declined-other-device = Transfer ditolak di perangkat lainmu.
core-transfer-account-arrive-intact-nothing = Akun tidak tiba dengan utuh, jadi tidak ada yang disimpan. Coba lagi.
core-transfer-number-entered-wrong-too = Angka dimasukkan salah terlalu sering. Mulai lagi.
core-transfer-something-went-wrong-between = Terjadi masalah antar perangkat. Coba lagi.
core-transfer-both-devices-same-side = Kedua perangkat berada di sisi transfer yang sama. Satu harus sudah masuk dan satunya baru.
core-transfer-the-number-was-entered-wrong-too = Angka dimasukkan salah terlalu sering di perangkat lainmu. Mulai lagi.
core-transfer-other-device-stopped-waiting = Perangkat lainmu berhenti menunggu. Mulai lagi.
core-transfer-cancelled-other-device = Transfer dibatalkan di perangkat lainmu.
core-transfer-lost-connection-relays-check = Koneksi ke relay terputus. Periksa koneksimu dan pastikan jam perangkat sudah benar.
core-transfer-nothing-happened-while-transfer = Tidak ada aktivitas selama beberapa saat, jadi transfer dihentikan. Mulai lagi saat kamu siap.
core-transfer-code-expired-start-again = Kode kedaluwarsa. Mulai lagi untuk mendapatkan yang baru.
core-transfer-reach-relays-check-connection = Tidak dapat menjangkau relay. Periksa koneksimu lalu coba lagi.

## Cara Vector terhubung: jaringan, alamat, dan statusnya.

core-network-valid-server-address = Itu bukan alamat server yang valid.
core-network-enter-b32-i2p-address = Masukkan alamat .b32.i2p.
core-network-enter-onion-address = Masukkan alamat .onion.
core-network-addresses-supported-yet = Alamat { $kind } belum didukung.
core-network-already-running = Sebuah jaringan sudah berjalan.
core-network-add-up-8-outproxies = Kamu dapat menambahkan hingga 8 outproxy.
core-network-enter-name-up-32 = Masukkan nama hingga 32 karakter.
core-network-enter-b32-i2p-i2p = Masukkan alamat .b32.i2p atau .i2p.
core-network-outproxy-already-list = Outproxy ini sudah ada dalam daftar.
core-network-keep-one-outproxy-turn = Biarkan satu outproxy aktif, atau aktifkan Hanya-I2P.
core-network-save-applies-until-vector = Tidak dapat menyimpan ini. Berlaku hingga Vector dimulai ulang.
core-network-i2p-address = Alamat I2P
core-network-vector-still-connecting = Vector masih menghubungkan.
core-network-still-connecting = { $network } masih menghubungkan.
core-network-cant-reach-tor = Tidak dapat menjangkau Tor di 127.0.0.1:{ $port }.
core-network-i2p-name-router-address = Nama I2P ini tidak ada di buku alamat routermu. Gunakan alamat .b32.i2p-nya.
core-network-i2p-address-online-right = Alamat I2P ini sedang tidak online.
core-network-outproxy-reach-server = Outproxy { $name } tidak dapat menjangkau server ini.
core-network-no-outproxy-here-allows = Tidak ada outproxy di sini yang mengizinkan port { $port }.
core-network-timed-out = Waktu habis.
core-network-use-wss-ws-i2p = Gunakan wss://, atau ws:// untuk alamat .i2p atau .onion.
core-network-relay-url-must-include = URL relay harus menyertakan host
core-network-server-only-reachable-over = Server ini hanya dapat dijangkau lewat { $network }.
core-network-vector-reach-addresses-yet = Vector belum dapat menjangkau alamat { $network }.
core-network-i2p-only-server-off = Hanya-I2P aktif, jadi server ini nonaktif.
core-network-i2p-reach-bare-ip = I2P tidak dapat menjangkau alamat IP langsung.
core-network-local-addresses-reachable-over = Alamat lokal tidak dapat dijangkau lewat I2P.
core-network-blocked = Diblokir: { $detail }
core-network-inside = Di dalam { $network }
core-network-through = Melalui { $address }-nya
core-network-through-tor = Melalui Tor
core-network-through-outproxy = Melalui outproxy { $name }
core-network-through-an-outproxy = Melalui outproxy
core-network-build-include = Versi ini tidak menyertakan { $network }.
core-network-look-up-i2p-only = Tidak dapat dicari dalam mode Hanya-I2P.
core-network-relay-list = Relay ini tidak mencantumkan { $noun }.
core-network-relay-lists = Relay ini mencantumkan { $noun }.
core-network-checked-serves = Terperiksa. Menyajikan { $host }.
core-network-address-serve-vector-use = Alamat ini tidak menyajikan { $host }. Vector tidak akan menggunakannya.
core-network-connect-check-address = Hubungkan ke { $network } untuk memeriksa alamat ini.
core-network-server-no-yet = Server ini belum memiliki { $address }.
core-network-cancelled = Dibatalkan.

## Wallpaper obrolan.

core-wallpaper-image-too-large-mb = Gambar terlalu besar ({ $size } MB). Wallpaper maksimal { $max } MB.
core-wallpaper-wallpapers-must-image-files = Wallpaper harus berupa file gambar.
core-wallpaper-svg-too-complex-use = SVG itu terlalu rumit untuk dijadikan wallpaper.
core-wallpaper-no-wallpaper-preview-publish = Tidak ada pratinjau wallpaper untuk dipublikasikan. Pilih gambar terlebih dahulu.
core-wallpaper-upload-failed = Unggah wallpaper gagal: { $error }
core-wallpaper-send-wallpaper-check-relays = Tidak dapat mengirim wallpaper. Pastikan relay yang kamu dan kontakmu gunakan bersama dapat dijangkau, lalu coba lagi. ({ $error })
core-wallpaper-download-failed = Unduh wallpaper gagal: { $error }
core-wallpaper-remove-wallpaper-check-relays = Tidak dapat menghapus wallpaper. Pastikan relay yang kamu dan kontakmu gunakan bersama dapat dijangkau, lalu coba lagi. ({ $error })

## Yang dapat diminta Mini App.

core-permission-read-clipboard = Baca Papan Klip
core-permission-write-clipboard = Tulis ke Papan Klip
core-permission-autoplay-media = Putar Media Otomatis
core-permission-screen-capture = Tangkapan Layar
core-permission-midi-devices = Perangkat MIDI
core-permission-keep-screen = Biarkan Layar Menyala
core-permission-speaker-selection = Pilihan Speaker
core-permission-light-sensor = Sensor Cahaya
core-permission-access-microphone-voice-chat = Mengakses mikrofonmu untuk obrolan suara atau perekaman
core-permission-access-camera-video-calls = Mengakses kameramu untuk panggilan video atau foto
core-permission-access-device-location = Mengakses lokasi perangkatmu
core-permission-read-text-from-clipboard = Membaca teks dari papan klipmu
core-permission-copy-text-clipboard = Menyalin teks ke papan klipmu
core-permission-enter-fullscreen-mode = Masuk ke mode layar penuh
core-permission-automatically-play-audio-video = Memutar audio dan video secara otomatis
core-permission-capture-screen-window = Menangkap layar atau jendelamu
core-permission-connect-midi-instruments-controllers = Terhubung ke instrumen dan pengontrol MIDI
core-permission-play-video-floating-window = Memutar video di jendela mengambang
core-permission-prevent-screen-from-sleeping = Mencegah layarmu tertidur
core-permission-choose-which-speaker-use = Memilih speaker yang digunakan untuk audio
core-permission-detect-device-acceleration-movement = Mendeteksi akselerasi dan gerakan perangkat
core-permission-detect-device-rotation-orientation = Mendeteksi rotasi dan orientasi perangkat
core-permission-access-compass-magnetic-field = Mengakses data kompas dan medan magnet
core-permission-detect-ambient-light-levels = Mendeteksi tingkat cahaya sekitar
core-permission-connect-bluetooth-devices = Terhubung ke perangkat Bluetooth
core-permission-camera = Kamera
core-permission-location = Lokasi
core-permission-fullscreen = Layar Penuh
core-permission-accelerometer = Akselerometer
core-permission-gyroscope = Giroskop
core-permission-magnetometer = Magnetometer
core-permission-bluetooth = Bluetooth

## Mini App.

core-miniapp-listing-keeps-app-id = Listing mempertahankan App ID-nya
core-miniapp-only-publisher-edit-listing = Hanya penerbitnya yang dapat mengedit listing ini
core-miniapp-realtime-unavailable = Realtime tidak tersedia: { $error }
core-miniapp-not-community-channel = Bukan kanal Komunitas
core-miniapp-invalid-mini-app = Mini App tidak valid: { $error }
core-miniapp-invalid-manifest-too-large = Manifes tidak valid: terlalu besar
core-miniapp-invalid-manifest = Manifes tidak valid: { $error }
core-search-prepare-failed = Gagal menyiapkan kueri pencarian: { $error }
core-search-query-failed = Gagal menjalankan kueri pencarian: { $error }
