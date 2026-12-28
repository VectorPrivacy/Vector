### ms: machine-drafted, awaiting review by native speakers.

## Uploading a file to a media server.

core-upload-stalled-accepted-nothing-bytes = Muat naik tersekat: { $server } tidak menerima apa-apa selama { $seconds } s ({ $sent } daripada { $total } bait dihantar)
core-upload-stalled-received-all-bytes = Muat naik tersekat: { $server } menerima kesemua { $total } bait tetapi tidak memberi jawapan dalam { $seconds } s
core-upload-request-failed = Permintaan muat naik gagal: { $error }
core-upload-no-upload-attempts-were = Tiada percubaan muat naik dibuat
core-upload-accepted-upload-but-blob = { $server } menerima muat naik tetapi blob tidak dapat diambil semula
core-upload-no-media-server-configured = Tiada pelayan media dikonfigurasikan.
core-upload-accept-files = { $host } tidak menerima fail { $kind }.
core-upload-refused-files-before = { $host } pernah menolak fail bersaiz { $size }.
core-upload-today-upload-allowance-used = Kuota muat naik { $limit } hari ini pada { $host } telah habis ({ $used } dimuat naik setakat ini). Ia ditetapkan semula pada tengah malam UTC.
core-upload-today-s-upload-allowance-on-is = Kuota muat naik hari ini pada { $host } telah habis. Ia ditetapkan semula pada tengah malam UTC.
core-upload-storage-full-delete-some = Storan anda pada { $host } penuh ({ $used } daripada { $limit }). Padam beberapa fail di sana, atau gunakan pelayan lain.
core-upload-storage-full = Storan anda pada { $host } penuh.
core-upload-allows-files-up-account = { $host } membenarkan fail sehingga { $limit } untuk akaun anda.
core-upload-accept-file-large = { $host } tidak akan menerima fail sebesar ini.
core-upload-accept-kind-file = { $host } tidak menerima jenis fail ini.
core-upload-only-takes-uploads-from = { $host } hanya menerima muat naik daripada akaun Vector yang dikenalinya. { $detail }
core-upload-rate-limiting-try-again = { $host } menghadkan kadar anda; cuba lagi dalam { $seconds } s.
core-upload-is-rate-limiting-you-try-again = { $host } menghadkan kadar anda; cuba lagi sebentar nanti.
core-upload-out-space = { $host } kehabisan ruang.
core-upload-blocked-file = { $host } telah menyekat fail ini.
core-upload-vector-checking-time-relays = Vector sedang menyemak masa dengan geganti anda; cuba lagi sebentar nanti.
core-upload-turn-decentralised-clock-settings = Hidupkan Jam nyahpusat dalam Tetapan, atau tetapkan jam peranti ini supaya dikemas kini secara automatik.
core-upload-rejected-upload-signature-timestamp = { $host } menolak cap masa tandatangan muat naik — jam peranti ini mungkin salah.
core-upload-rejected-upload-authorization = { $host } menolak kebenaran muat naik ({ $detail }).
core-upload-hit-internal-error = { $host } mengalami ralat dalaman.
core-upload-refused-vector-upload-signature = { $host } menolak tandatangan muat naik Vector ({ $detail }).
core-upload-having-trouble-http = { $host } menghadapi masalah (HTTP { $status }).
core-upload-request-failed-short = Permintaan muat naik gagal
core-upload-cancelled = Muat naik dibatalkan
core-upload-stalled = Muat naik tersekat
core-upload-stopped-accepting-file-mid = { $host } berhenti menerima fail di tengah jalan.
core-upload-could-not-reached = { $host } tidak dapat dihubungi.
core-upload-altered-file-instead-storing = { $host } mengubah fail itu dan bukannya menyimpannya.
core-upload-no-media-server-is-configured-add = Tiada pelayan media dikonfigurasikan. Tambah satu dalam Tetapan → Rangkaian.
core-upload-no-media-server-accepted = Tiada pelayan media menerima fail itu:
core-upload-i2p-only-media-servers = Mod I2P Sahaja dihidupkan, jadi pelayan media anda dimatikan.
core-upload-take-uploads-from-account = { $host } tidak akan menerima muat naik daripada akaun ini.
core-upload-allows-files-up = { $host } membenarkan fail sehingga { $bytes }.
core-upload-invalid-server-url = URL pelayan tidak sah: { $error }
core-upload-clock-slow = { $host } menyatakan jam peranti ini perlahan kira-kira { $span }. { $hint }
core-upload-clock-fast = { $host } menyatakan jam peranti ini cepat kira-kira { $span }. { $hint }
core-span-seconds = { $count ->
   *[other] { $count } saat
}
core-span-minutes = { $count ->
   *[other] { $count } minit
}
core-span-hours = { $count ->
   *[other] { $count } jam
}
core-span-days = { $count ->
   *[other] { $count } hari
}

## Adding a media server.

core-media-server-url-cannot-empty = URL tidak boleh kosong
core-media-server-url-must-use-https = URL mesti menggunakan https:// atau http://
core-media-server-url-must-include-host = URL mesti mengandungi hos
core-media-server-invalid-url = URL tidak sah: { $error }

## Reacting to a message.

core-reaction-message-reached-reaction-limit = Mesej ini telah mencapai had reaksi
core-reaction-used-all-new-reactions = Anda telah menggunakan semua reaksi baharu pada mesej ini

## One-to-one calls.

core-call-calls-not-available = Panggilan tidak tersedia
core-call-voice-available-platform-yet = Suara belum tersedia pada platform ini
core-call-not-available-platform = Tidak tersedia pada platform ini
core-call-not-valid-npub = Bukan npub yang sah
core-call-leave-voice-channel-first = Keluar daripada saluran suara dahulu
core-call-already-call = Sudah dalam panggilan
core-call-no-incoming-call-accept = Tiada panggilan masuk untuk diterima
core-call-no-call = Tiada panggilan
core-call-they-cannot-receive-video = Mereka tidak dapat menerima video
core-call-their-vector-cannot-play = Vector mereka tidak boleh memainkan video anda. Versi lebih baharu boleh.
core-call-screen-recording-off-vector = Rakaman skrin dimatikan untuk Vector dalam Tetapan Sistem

## Voice channels in a community.

core-voice-not-call = Tidak dalam panggilan ini
core-voice-unavailable = Suara tidak tersedia: { $error }
core-voice-end-call-first = Tamatkan panggilan anda dahulu
core-voice-channel = Itu bukan saluran suara
core-voice-channel-key-hasn-arrived = Kunci saluran ini belum tiba
core-voice-connect-channel = Anda tidak boleh bersambung ke saluran ini
core-voice-share-video-channel = Anda tidak boleh berkongsi video dalam saluran ini
core-voice-not-in-that-call = Tidak dalam panggilan itu
core-voice-moderator-muted-call = Seorang moderator telah menyenyapkan anda dalam panggilan ini
core-voice-moderator-deafened-call = Seorang moderator telah mematikan pendengaran anda dalam panggilan ini
core-voice-video-ready-call-yet = Video belum sedia dalam panggilan ini
core-voice-they-share-video-here = Mereka tidak boleh berkongsi video di sini
core-voice-no-such-channel = Tiada saluran sedemikian

## Moderation policies a community can start from: names, descriptions, examples and settings.

core-preset-one-message = { $count ->
   *[other] { $count } padanan
} dalam satu mesej
core-preset-window = { $count ->
   *[other] { $count } padanan
} dalam tempoh itu
core-preset-trips = Bertindak pada { $thresholds }.
core-preset-list-matched-whole-words = { $count ->
   *[other] { $count } perkataan
} dalam senarai, dipadankan sebagai perkataan penuh kecuali anda mengapitnya dengan *.
core-preset-link-domains = Domain pautan
core-preset-blocked-subdomains-included = { $count ->
   *[other] { $count } domain
} disekat, termasuk subdomain.
core-preset-same-message-repeated = Mesej sama diulang
core-preset-one-account-posting-same = Satu akaun menghantar perkara yang sama berulang kali dalam { $minutes ->
   *[other] { $minutes } minit
}. Huruf besar/kecil, tanda baca dan digit diabaikan, jadi mengubahnya tidak membantu.
core-preset-one-account-posting-the-same-thing = Satu akaun menghantar perkara yang sama berulang kali. Huruf besar/kecil, tanda baca dan digit diabaikan, jadi mengubahnya tidak membantu.
core-preset-posting-too-fast = Menghantar terlalu pantas
core-preset-one-account-messages-counted = Mesej satu akaun dikira dalam mana-mana { $seconds ->
   *[other] { $seconds } saat
}, apa pun isinya.
core-preset-mass-tagging = Penandaan beramai-ramai
core-preset-how-many-distinct-people = Berapa ramai orang BERBEZA yang dinamakan dalam satu mesej. Menanda orang yang sama berulang kali dikira sekali.
core-preset-many-accounts-one-line = Banyak akaun, satu baris
core-preset-more-separate-accounts-posting = { $count } atau lebih akaun berasingan menghantar baris yang sama pada masa yang sama. Ciri sebuah serbuan.
core-preset-join-flood = Banjir penyertaan
core-preset-more-joins-within-minutes = { $count } atau lebih penyertaan dalam { $minutes ->
   *[other] { $minutes } minit
}.
core-preset-new-account = Akaun baharu
core-preset-joined-less-than-hours = Menyertai kurang daripada { $hours ->
   *[other] { $hours } jam
} lalu.
core-preset-barely-posted = Hampir tidak pernah menghantar
core-preset-posted-most = Telah menghantar paling banyak { $count ->
   *[other] { $count } mesej
}.
core-preset-someone-posts-word-from = Seseorang menghantar perkataan daripada senarai anda.
core-preset-words-catch = Perkataan untuk ditangkap
core-preset-one-per-line-use = Satu setiap baris. Gunakan *perkataan* untuk memadankan di dalam perkataan yang lebih panjang.
core-preset-someone-posts-link-domain = Seseorang menghantar pautan ke domain dalam senarai anda.
core-preset-domains-block = Domain untuk disekat
core-preset-one-per-line-matches = Satu setiap baris. Memadankan domain dan subdomainnya.
core-preset-one-account-posting-same-thing-over-over = Satu akaun menghantar perkara yang sama berulang kali dalam masa setengah jam. Huruf besar/kecil, tanda baca dan digit diabaikan, jadi mengubahnya tidak membantu.
core-preset-one-message-naming-crowd = Satu mesej yang menamakan ramai orang. Mengira orang yang berbeza, jadi dua puluh ping kepada seorang dikira seorang — menjengkelkan, tetapi bukan serbuan.
core-preset-one-account-posting-faster = Satu akaun menghantar lebih pantas daripada kelajuan menaip yang munasabah, apa pun isinya. Menangkap pengirim spam yang mengubah teksnya sedikit supaya nampak berbeza setiap kali.
core-preset-over-how-many-seconds = Dalam berapa saat
core-preset-span-counts-within-10 = Tempoh pengiraan. 10 menangkap lonjakan; 60 menangkap banjir yang berpanjangan.
core-preset-separate-accounts-posting-same = Akaun berasingan menghantar baris yang sama pada masa yang sama. Ciri sebuah serbuan.
core-preset-vector-defaults = Lalai Vector
core-preset-raid-detection-running-here = Pengesanan serbuan, sudah berjalan di sini. Buka untuk membaca setiap peraturan, atau simpan versi anda sendiri.
core-preset-swarm-fresh-accounts-posting = Sekumpulan akaun baharu menghantar satu baris
core-preset-built-anti-raid-policy = Dasar Anti-Serbuan Terbina Dalam: mengesan serbuan secara proaktif dan memberi amaran dengan senarai suspek untuk tindakan pantas.
core-preset-what-these-rules-do = Apa yang peraturan ini lakukan
core-preset-every-rule-runs-here = Setiap peraturan yang berjalan di sini, mengikut urutan.
core-preset-how-much-takes-trip = Berapa banyak yang diperlukan untuk mencetus peraturan, dan seberapa yakin hasilnya.
core-preset-scam-links = Pautan Penipuan
core-preset-blocks-link-shorteners-redirectors = Menyekat pemendek dan pengalih pautan yang menjadi tempat penipuan bersembunyi.
core-preset-claim-airdrop-bit-ly = Tuntut airdrop anda di bit.ly/…
core-preset-only-catches-shorteners-bundled = Hanya menangkap pemendek dalam senarai terbungkus, serta mana-mana domain yang anda tambah.
core-preset-also-block-these-domains = Sekat juga domain ini
core-preset-one-per-line-bundled = Satu setiap baris. Senarai pemendek terbungkus sentiasa disertakan.
core-preset-never-flag-these-domains = Jangan sekali-kali tandakan domain ini
core-preset-own-links-docs-anything = Pautan anda sendiri, dokumen, apa-apa yang anda percayai.
core-preset-no-spam = Tiada Spam
core-preset-same-message-over-over = Mesej yang sama berulang kali, daripada satu akaun atau banyak.
core-preset-same-pitch-twelve-times = Tawaran yang sama, dua belas kali
core-preset-counts-shapes-not-words = Mengira bentuk, bukan perkataan: mengubah huruf besar/kecil, tanda baca atau digit tidak membantu pengirim spam.
core-preset-word-filter = Penapis Perkataan
core-preset-any-list-words-choose = Mana-mana senarai perkataan pilihan anda, dengan pengecualian bagi setiap saluran.
core-preset-spoilers-slurs-scam-phrase = Spoiler, cacian, atau frasa penipuan
core-preset-whole-words-default-filtering = Perkataan penuh secara lalai, jadi menapis "art" tidak menjejaskan "start".
core-preset-allowed-these-channels = Dibenarkan dalam saluran ini
core-preset-filter-ignores-these-channels = Penapis mengabaikan sepenuhnya saluran ini.
core-preset-mass-tagging-name = Penandaan Beramai-ramai
core-preset-one-message-names-crowd = Satu mesej yang menamakan ramai orang, bukan seorang.
core-preset-post-tagging-twelve-people = Hantaran yang menanda dua belas orang sekali gus
core-preset-counts-distinct-people-per = Mengira orang yang berbeza bagi setiap mesej: memping seorang dua puluh kali dikira seorang, kerana memang begitu.
core-preset-announcement-channels-where-tagging = Saluran pengumuman yang memang bertujuan menanda semua orang.
core-preset-rate-limit = Had Kadar
core-preset-too-many-messages-too = Terlalu banyak mesej terlalu pantas daripada satu akaun, apa pun isinya.
core-preset-twelve-messages-ten-seconds = Dua belas mesej dalam sepuluh saat
core-preset-counts-messages-not-content = Mengira mesej, bukan kandungan: penaip pantas dalam saluran yang rancak boleh mencetusnya, jadi pratonton sebelum mendayakan.
core-preset-start-from-scratch = Mula dari kosong
core-preset-empty-policy-name-add = Dasar kosong. Namakannya, tambah peraturan yang anda mahu, pratonton sebelum apa-apa dijalankan.
core-preset-whatever-community-actually-needs = Apa sahaja yang sebenarnya diperlukan komuniti ini
core-preset-policy-no-rules-catches = Dasar tanpa peraturan tidak menangkap apa-apa, dan pratonton akan memberitahu anda.
core-preset-policy-name = Nama dasar
core-preset-what-will-see-list = Apa yang anda akan lihat dalam senarai.
core-preset-add-many-like-any = Tambah seberapa banyak yang anda mahu. Mana-mana satu boleh mensabitkan dengan sendirinya.
core-preset-these-channels-ignored-entirely = Saluran ini diabaikan sepenuhnya.
core-preset-new-policy = Dasar baharu
core-preset-words = Perkataan
core-preset-patterns = Corak
core-preset-rules = Peraturan
core-preset-expressions = { $count ->
   *[other] { $count } ungkapan
} dipadankan dengan setiap mesej.
core-preset-hits = { $count ->
   *[other] { $count } padanan
}
core-preset-then = { $first }, kemudian { $next }

## Why a moderation policy flagged a member, in its preview.

core-policy-posted-same-message-other = Menghantar mesej yang sama dengan { $count } { $count ->
   *[other] ahli lain
} — “{ $quoted }”
core-policy-joined-burst = Menyertai dalam lonjakan { $count }
core-policy-barely-posted = Hampir tidak pernah menghantar
core-policy-repeated-one-message-times = Mengulang satu mesej { $count ->
   *[other] { $count } kali
}
core-policy-posted-flagged-link = Menghantar { $count ->
   *[other] { $count } pautan yang ditandakan
}
core-policy-posted-flagged-link-s = Menghantar { $count ->
   *[other] { $count } pautan yang ditandakan
}: { $domains }
core-policy-used-time = Menggunakan { $name } { $count ->
   *[other] ({ $count } kali)
}
core-policy-matched-rule = Memadankan peraturan { $rule }
core-policy-long-standing-member = Ahli lama
core-policy-sent-messages = Menghantar { $count ->
   *[other] { $count } mesej
} dalam { $seconds } s

## Why the raid check suspects a member, or clears one.

core-raid-community-owner = Pemilik komuniti
core-raid-holds-role = Memegang peranan
core-raid-posted-same-message-other = Menghantar mesej yang sama dengan { $count } { $count ->
   *[other] ahli lain
}
core-raid-joined-last-24h = Menyertai dalam 24 jam lepas
core-raid-never-posted = Tidak pernah menghantar
core-raid-only-message = Hanya { $count ->
   *[other] { $count } mesej
}
core-raid-repeats-one-message = Mengulang satu mesej
core-raid-long-standing-active-member = Ahli lama yang aktif
core-raid-varied-conversation-history = Sejarah perbualan yang pelbagai

## Communities: permissions, roles, channels, invites and moderation. Errors start with a small letter in English because the app shows them as they are written; begin them however suits your language.

core-community-svg-supported-community-icons = SVG tidak disokong untuk ikon atau sepanduk komuniti
core-community-relay-stopped-answering = Geganti berhenti menjawab
core-community-still-connecting-wait-moment = { $network } masih bersambung. Tunggu sebentar dan cuba lagi.
core-community-none-community-relays-reachable = Tiada geganti komuniti ini yang dapat dicapai pada { $network }.
core-community-no-relay-accepted-event = Tiada geganti yang menerima peristiwa itu
core-community-no-relay-accepted-the-event-within = Tiada geganti yang menerima peristiwa itu dalam { $seconds } s
core-community-only-community-staff-hold = Hanya kakitangan komuniti memegang kunci tulis komuniti ini; minta pentadbir menghantar semula kenaikan pangkat anda
core-community-already-invite-link-labeled = Anda sudah mempunyai pautan jemputan berlabel “{ $label }”. Pilih label lain.
core-community-needs-permission = { $action } memerlukan kebenaran { $permission }
core-community-category-needs-name = Kategori memerlukan nama
core-community-holds-most-categories = Sesebuah komuniti boleh mempunyai paling banyak { $max } kategori
core-community-no-room-another-category = Tiada ruang untuk kategori lain
core-community-no-room-between-those = Tiada ruang antara kategori tersebut
core-community-no-room-between-those-channels = Tiada ruang antara saluran tersebut
core-community-category-sets-own-permissions = Kategori ini menetapkan kebenarannya sendiri, jadi saluran di dalamnya memerlukan Urus Peranan untuk mengawalnya
core-community-duplicate-private-channel-read = Anda tidak boleh menggandakan saluran persendirian yang tidak dapat anda baca
core-community-channel-permissions-set-above = Saluran ini mempunyai kebenaran yang ditetapkan di atas peranan anda, jadi hanya orang yang lebih tinggi daripada anda boleh menggandakannya
core-community-channel-made-but-not = Saluran telah dicipta, tetapi tidak semuanya disalin kepadanya: { $error }
core-community-no-room-order-these = Tiada ruang untuk menyusun ini
core-community-making-channel-private-needs = Menjadikan saluran persendirian memerlukan komuniti menggunakan peranan baharu
core-community-only-edit-private-channel = Anda hanya boleh menyunting saluran persendirian yang dapat anda baca
core-community-turn-view-channel-back = Hidupkan semula “Lihat Saluran” untuk semua orang sebelum menjadikan saluran ini awam
core-community-channel-public-every-member = Saluran ini awam: setiap ahli sudah boleh membacanya
core-community-channel-is-public-every-member-already = Saluran ini awam — setiap ahli sudah boleh membacanya
core-community-not-authorized-manage-channel = Tidak dibenarkan mengurus akses saluran ini
core-community-channel-no-permission-less = Saluran ini tiada peranan akses tanpa kebenaran untuk diberikan
core-community-channel-public-there-no = Saluran ini awam — tiada akses untuk ditarik balik
core-community-owner-supreme-cannot-removed = Pemilik adalah tertinggi dan tidak boleh dialih keluar
core-community-channel-access-role-not = Peranan akses saluran ini belum dilipat — cuba lagi apabila satah kawalan menyediakannya
core-community-we-hold-no-key = Kami tidak memegang kunci untuk saluran ini, jadi kami tidak dapat memutarkannya
core-community-roster-read-whole-no = Senarai ahli tidak dapat dibaca sepenuhnya, jadi belum ada saluran yang diputarkan
core-community-the-roster-couldn-t-be-read = Senarai ahli tidak dapat dibaca sepenuhnya, jadi belum ada saluran yang diputarkan; mencuba lagi pada susulan seterusnya
core-community-too-many-invite-links = Terlalu banyak pautan jemputan untuk disegerakkan: batalkan beberapa, atau biarkan tamat tempoh, dahulu
core-community-private-channel-key-not = Kunci saluran persendirian ini belum tiba
core-community-copy-invite-list-read = Salinan senarai jemputan anda tidak dapat dibaca, jadi ia tidak ditimpa: { $error }
core-community-channel-pins-sealed-under = Semat saluran ini dimeteraikan di bawah kunci yang tidak anda miliki; menyemat akan memadamkannya
core-community-channel-already-holds-pins = Saluran ini sudah mempunyai { $max } semat; nyahsemat satu dahulu
core-dm-already-holds-pins = Sembang ini sudah ada { $max } semat. Nyahsemat satu dahulu.
core-community-message-not-found-device = Mesej tidak ditemui dalam sejarah peranti ini
core-community-message-wrap-no-longer = Bungkusan mesej itu tidak lagi disediakan oleh geganti komuniti ini
core-community-message-from-key-epoch = Mesej itu daripada epok kunci yang tidak lagi dipegang peranti ini
core-community-message-seal-form-cannot = Bentuk meterai mesej ini tidak boleh disemat
core-community-message-proof-did-not = Bukti mesej ini tidak lulus pengesahan
core-community-message-from-root-epoch = Mesej itu daripada epok akar yang tidak lagi dipegang peranti ini
core-community-no-invite-list-found = Tiada senarai jemputan ditemui untuk dibatalkan
core-community-control-plane-read-whole = Satah Kawalan tidak dapat dibaca sepenuhnya
core-community-invite-expired = Jemputan ini telah tamat tempoh
core-community-invite-link-been-revoked = Pautan jemputan ini telah dibatalkan
core-community-invite-bundle-not-found = Berkas jemputan tidak ditemui pada geganti
core-community-timed-out-here-until = Anda dikenakan timeout di sini sehingga { $time }
core-community-not-authorized-kick-member = Tidak dibenarkan menendang ahli ini
core-community-only-time-out-members = Anda hanya boleh mengenakan timeout kepada ahli di bawah anda, dengan Timeout Ahli
core-community-nickname-hold-line-breaks = Nama panggilan tidak boleh mengandungi pemisah baris atau aksara kawalan
core-community-nickname-most-characters = Nama panggilan paling panjang { $max } aksara
core-community-change-nickname-here = Anda tidak boleh menukar nama panggilan anda di sini
core-community-only-change-nicknames-members = Anda hanya boleh menukar nama panggilan ahli di bawah anda, dengan Urus Nama Panggilan
core-community-do-not-outrank-member = Anda tidak lebih tinggi daripada ahli ini
core-community-rescuing-stranded-members-requires = Menyelamat ahli yang terdampar memerlukan kuasa putaran (pemilik atau Larang Ahli)
core-community-rescue-requires-split-community = Penyelamatan memerlukan komuniti berpecah (tiada pk kawalan dipegang)
core-community-dissolved-accepts-no-new = Komuniti ini telah dibubarkan — ia tidak menerima tindakan moderasi baharu
core-community-hide-message-channel = Anda tidak boleh menyembunyikan mesej itu dalam saluran ini
core-community-hide-system-channel = Anda tidak boleh menyembunyikan mesej sistem dalam saluran ini
core-community-only-owner-dissolve-community = Hanya pemilik boleh membubarkan komuniti
core-community-been-dissolved-cannot-founded = Komuniti ini telah dibubarkan; ia tidak boleh diasaskan semula
core-community-founding-requires-ban-permission = Pengasasan semula memerlukan kebenaran Larang Ahli dan kedudukan lebih tinggi daripada setiap ahli yang dialih keluar
core-community-control-plane-too-deep = Satah kawalan komuniti terlalu dalam untuk dibaca sepenuhnya sekarang; pengasasan semula dihentikan supaya tiada ahli ditinggalkan.
core-community-do-member = Anda tidak boleh berbuat demikian kepada ahli ini
core-community-move-them-voice-channel = Alihkan mereka ke saluran suara
core-community-banned-from-community = Anda dilarang daripada komuniti ini
core-community-fragment-would-not-open = Satu serpihan tidak dapat dibuka, dan ia mungkin salinan terbaharu — enggan menulis
core-community-no-relay-we-write = Tiada geganti tempat kami menulis yang menjawab bacaan
core-community-hold-fragments-refusing-rewrite = Memegang { $count } daripada { $total } serpihan — enggan menulis semula set yang belum kami baca sepenuhnya
core-community-tombstone-published-but-relays = Batu nisan telah diterbitkan tetapi tiada pada geganti
core-community-admin-rights-synced-device = Hak pentadbir anda belum disegerakkan pada peranti ini — buka semula komuniti dan cuba lagi
core-community-founded-mid-action-epoch = Komuniti diasaskan semula di tengah tindakan (epok { $old } -> { $new }); cuba lagi
core-community-hold-community-staff-write = Anda tidak memegang kunci tulis kakitangan komuniti ini, jadi anda belum boleh menaikkan pangkat kepada kakitangan
core-community-held-staff-write-key = Kunci tulis kakitangan komuniti ini yang dipegang telah rosak; segerakkan semula sebelum menaikkan pangkat
core-community-only-community-owner-grant = Hanya pemilik komuniti boleh memberikan @admin
core-community-only-community-owner-revoke = Hanya pemilik komuniti boleh menarik balik @admin
core-community-managing-roles-needs-manage = Mengurus peranan memerlukan kebenaran Urus Peranan
core-community-role-current-state-could = Keadaan semasa peranan ini tidak dapat diambil; cuba lagi apabila geganti menyediakan satah kawalan
core-community-holds-most-roles = Sesebuah komuniti boleh mempunyai paling banyak { $max } peranan
core-community-there-no-room-beneath = Tiada ruang di bawah peranan anda untuk yang baharu; susun semula peranan dahulu
core-community-give-role-permissions-hold = Anda tidak boleh memberi peranan kebenaran yang tidak anda miliki
core-community-only-edit-roles-beneath = Anda hanya boleh menyunting peranan di bawah peranan anda
core-community-role-channel-changed-once = Saluran sesuatu peranan tidak boleh diubah selepas ia dicipta
core-community-move-permissions-hold = Anda tidak boleh mengalihkan "{ $role }": ia mempunyai kebenaran yang tidak anda miliki
core-community-still-uses-legacy-roster = Komuniti ini masih menggunakan senarai ahli lama
core-community-roles-read-try-again = Peranan komuniti tidak dapat dibaca; cuba lagi
core-community-no-room-left-bottom = Tiada ruang lagi di bahagian bawah; susun semula peranan dahulu
core-community-only-move-roles-beneath = Anda hanya boleh mengalihkan peranan di bawah peranan anda, ke tempat di bawah peranan anda
core-community-no-room-between-those-roles-move = Tiada ruang antara peranan tersebut; alihkan jiran dahulu
core-community-moving-there-would-take = Mengalihkan "{ $role }" ke sana akan mengambilnya daripada ahli yang tidak boleh anda berikan kepadanya
core-community-only-delete-roles-beneath = Anda hanya boleh memadam peranan di bawah peranan anda
core-community-give-everyone-permissions-hold = Anda tidak boleh memberi semua orang kebenaran yang tidak anda miliki
core-community-only-channel-permissions-set = Hanya kebenaran saluran boleh ditetapkan bagi setiap saluran
core-community-no-such-channel-category = Tiada saluran atau kategori sedemikian
core-community-owner-holds-every-permission = Pemilik memegang setiap kebenaran di mana-mana
core-community-only-set-permissions-hold = Anda hanya boleh menetapkan kebenaran yang anda miliki, untuk peranan dan ahli di bawah anda
core-community-syncing-swaps-permissions-set = Penyegerakan menukar kebenaran yang tidak dapat anda tetapkan; minta seseorang yang boleh
core-community-change-who-see-private = Anda tidak boleh menukar siapa yang boleh melihat saluran persendirian ini: anda sendiri tiada akses kepadanya.
core-community-device-hold-channel-key = Peranti ini tidak memegang kunci saluran itu
core-community-active-signer-account = Penandatangan aktif bukan akaun ini
core-community-roster-read-whole-no-key-delivered = Senarai ahli tidak dapat dibaca sepenuhnya; tiada kunci dihantar
core-community-only-owner-moves-community = Hanya pemilik boleh memindahkan komuniti ke peranan baharu
core-community-already-uses-new-roles = Komuniti ini sudah menggunakan peranan baharu
core-community-moves-new-roles-most = Sesebuah komuniti berpindah ke peranan baharu dengan paling banyak { $max } saluran
core-community-too-many-roles-carry = Terlalu banyak peranan untuk dibawa
core-community-the-control-plane-couldn-t-be = Satah kawalan tidak dapat dibaca sepenuhnya; tiada apa-apa diubah
core-community-member-holds-permissions-their = Ahli ini memegang kebenaran yang tidak anda miliki, jadi keputusan mereka tidak dapat dikekalkan; minta seseorang yang memegangnya
core-community-member-decided-more-than = Ahli ini membuat keputusan lebih daripada yang dapat dikekalkan oleh satu rekod; tiada apa-apa diubah
core-community-member-earlier-record-being = Rekod terdahulu ahli ini tidak disediakan; tiada apa-apa diubah, cuba lagi sebentar nanti
core-community-only-owner-sets-owner = Hanya pemilik menetapkan peranan pemilik
core-community-owner-holds-roles-only = Pemilik memegang peranan hanya pada peranan baharu
core-community-only-change-roles-members = Anda hanya boleh menukar peranan ahli di bawah anda
core-community-grant-beneath-own-role = Anda tidak boleh memberikan "{ $role }": ia tidak berada di bawah peranan anda
core-community-remove-beneath-own-role = Anda tidak boleh mengalih keluar "{ $role }": ia tidak berada di bawah peranan anda
core-community-member-holds-most-roles = Seorang ahli boleh memegang paling banyak { $max } peranan
core-community-give-opens-access-someone = Anda tidak boleh memberikan { $what }: ia membuka { $channels } yang anda tiada akses kepadanya. Seseorang yang mempunyai akses perlu melakukannya, atau dapatkan akses dahulu.
core-community-member-current-grant-could = Pemberian semasa ahli ini tidak dapat diambil; cuba lagi apabila geganti menyediakan satah kawalan
core-community-editing-banlist-needs-ban = Menyunting senarai larangan memerlukan kebenaran Larang Ahli
core-community-you-do-not-outrank-a-member = Anda tidak lebih tinggi daripada ahli yang menjadi sasaran larangan ini
core-community-private-channel-details-sealed = Butiran saluran persendirian ini dimeteraikan di bawah kunci yang tiada pada peranti ini
core-community-history-read-full-try = Sejarah komuniti ini tidak dapat dibaca sepenuhnya; cuba lagi sebentar nanti

## Moving a community to new relays, step by step.

core-move-relay-address = { $address } bukan alamat geganti
core-move-community-needs-least-one = Sesebuah komuniti memerlukan sekurang-kurangnya satu geganti
core-move-community-lists-most-relays = Sesebuah komuniti menyenaraikan paling banyak { $max } geganti
core-move-answer = { $relay } tidak menjawab
core-move-account-changed-during-move = Akaun bertukar semasa pemindahan
core-move-accept-which-concord-community = { $relay } tidak menerima { $what }, yang diperlukan komuniti Concord, jadi tiada apa-apa diubah. Ia menyatakan: { $error }
core-move-rate-limiting-check-relay = Ia menghadkan kadar semakan, dan geganti yang menggugurkan apa yang diterimanya ketika sibuk akan kehilangan hantaran komuniti ini apabila sibuk.
core-move-said-saved-test-but = { $relay } menyatakan ia menyimpan { $what } ujian tetapi tidak menyediakannya semula, jadi tiada apa-apa diubah.{ $load }
core-move-only-reached-over-device = { $relay } hanya dapat dicapai melalui { $kind }, dan peranti ini tidak menggunakan { $kind } sekarang, jadi ia tidak dapat disemak dan tiada apa-apa diubah.
core-move-checking = Menyemak { $relay }
core-move-checking-relays = Menyemak { $count ->
   *[other] { $count } geganti
}
core-move-copying-message-history-far = Menyalin sejarah mesej ({ $count } setakat ini)
core-move-refused-some-message-history = { $relay } menolak sebahagian sejarah mesej ({ $error })
core-move-catching-up-anything-posted = Mengejar apa-apa yang dihantar sementara itu
core-move-channel-histories-read-whole = { $count ->
   *[other] { $count } sejarah saluran
} tidak dapat dibaca sepenuhnya daripada geganti lama, jadi sebahagian hantaran lama mungkin tiada pada yang baharu
core-move-reading-community-from-relays = Membaca komuniti daripada gegantinya
core-move-none-relays-could-read = Tiada geganti komuniti yang dapat dibaca
core-move-read-end = { $relay } tidak dapat dibaca hingga akhir
core-move-read-whole = Ia tidak dapat dibaca sepenuhnya
core-move-community-rules-read-full = Peraturan komuniti ini tidak dapat dibaca sepenuhnya ({ $error }), jadi tiada apa-apa diubah.
core-move-parts-community-history-read = { $count ->
   *[other] { $count } bahagian
} sejarah komuniti tidak dapat dibaca sepenuhnya daripada geganti lamanya
core-move-copying-community-structure = Menyalin struktur komuniti
core-move-accept-all-community-events = { $relay } tidak menerima semua peristiwa komuniti, jadi tiada apa-apa diubah. Ia menyatakan: { $error }
core-move-confirming-holds = Mengesahkan { $relay } menyimpannya
core-move-accepted-community-events-but = { $relay } menerima peristiwa komuniti tetapi tidak menyediakan semuanya semula, jadi tiada apa-apa diubah.
core-move-announcing-move = Mengumumkan pemindahan
core-move-community-no-longer-held = Komuniti ini tidak lagi dipegang
core-move-community-relays-changed-while = Geganti komuniti berubah semasa pemindahan ini berjalan, jadi tiada apa-apa diumumkan; cuba lagi
core-move-none-current-relays-took = Tiada geganti semasa yang menerima pengumuman, jadi ahli tidak dapat mengetahui tentang pemindahan dan tiada apa-apa diubah ({ $error })
core-move-take-announcement = { $relay } tidak menerima pengumuman ({ $error })
core-move-updating-community-list = Mengemas kini senarai komuniti anda

## Posting in a community channel.

core-channel-join-calls-channel = Anda tidak boleh menyertai panggilan dalam saluran ini
core-channel-only-channel-writers-post = Hanya penulis saluran ini boleh menghantar di sini

## Unlocking and encrypting your data.

core-crypto-account-changed-before-write = Akaun bertukar sebelum penulisan ini; kuncinya tidak lagi dibuka
core-crypto-decryption-failed-wrong-key = Penyahsulitan gagal (kunci salah atau data rosak)
core-crypto-account-key-derivation-from = Terbitan kunci akaun ini datang daripada Vector yang lebih baharu; kemas kini untuk membukanya
core-crypto-account-key-derivation-record = Rekod terbitan kunci akaun ini rosak
core-crypto-account-encryption-changed-while = Penyulitan akaun ini berubah semasa pembukaan kunci; masukkan PIN anda semula
core-crypto-incorrect-password = Kata laluan salah
core-crypto-encryption-failed = Penyulitan gagal: { $error }
core-crypto-file-too-large-encrypt = Fail terlalu besar untuk disulitkan sebagai satu lampiran (melebihi 64 GiB)
core-crypto-refusing-download-name-outside = Enggan menerima nama muat turun di luar folder muat turun
core-crypto-file-changed-while-being = Fail berubah semasa dihantar. Lampirkan semula untuk menghantarnya.

## Deleting messages.

core-delete-account-changed-before-deletion = Akaun bertukar sebelum pemadaman ditandatangani

## Emoji packs.

core-emoji-pack-not-found-any = Pek tidak ditemui pada mana-mana geganti
core-emoji-equip-most-packs-remove = Anda boleh memakai paling banyak { $max } pek. Alih keluar satu untuk menambah yang lain.
core-emoji-pack-hold-most-emojis = Satu pek boleh memuatkan paling banyak { $max } emoji.
core-emoji-cannot-delete-pack-own = Tidak boleh memadam pek yang bukan milik anda
core-emoji-account-swapped-during-reorder = Akaun bertukar semasa penyusunan semula — dibatalkan

## Sending messages and files.

core-send-too-large-send-once = Terlalu besar untuk dihantar: { $size } selepas disulitkan, geganti menerima paling banyak 64 KB
core-send-read-file = Tidak dapat membaca fail: { $error }
core-send-upload-failed = Muat naik gagal:
core-send-upload-failed-error = Muat naik gagal: { $error }
core-send-no-relay-accepted-message = Tiada geganti yang menerima mesej itu.
core-send-failed-send-dm-after = Gagal menghantar mesej terus selepas { $max } percubaan (tiada geganti menerima bungkusan hadiah)
core-send-invalid-npub = npub tidak sah: { $error }

## I2P: the router, its SAM bridge and outproxies.

core-i2p-service-port-i2p-sam = Perkhidmatan pada port { $port } bukan jambatan SAM I2P.
core-i2p-sam-port = SAM { $version } pada port { $port }
core-i2p-not-answering = Tidak menjawab
core-i2p-building = Membina… { $seconds } s
core-i2p-off-i2p-only = Mati (I2P Sahaja)
core-i2p-no-outproxy-answering = Tiada proksi keluar yang menjawab
core-i2p-through = Melalui { $name }
core-i2p-not-used-yet = Belum digunakan
core-i2p-reach-i2p-router-127 = Tidak dapat mencapai penghala I2P anda di 127.0.0.1:{ $port }.
core-i2p-router-open-session = Penghala anda tidak dapat membuka sesi: { $error }
core-i2p-lost-i2p-session-reconnecting = Sesi I2P terputus. Menyambung semula.
core-i2p-refused-port = Port { $port } ditolak ({ $code })
core-i2p-busy = Sibuk ({ $code })
core-i2p-router-closed-session = Penghala menutup sesi
core-i2p-router-closed-connection = Penghala menutup sambungan
core-i2p-no-router-answered-port = Tiada penghala yang menjawab pada port { $port }
core-i2p-found-router-sam = Penghala ditemui. SAM { $version }.
core-i2p-no-router-answered-on-this-port = Tiada penghala yang menjawab pada port ini.
core-i2p-port-sam-bridge = Port ini bukan jambatan SAM.
core-i2p-router-asks-sam-username = Penghala anda meminta nama pengguna dan kata laluan SAM.
core-i2p-router-turned-down-sam = Penghala anda menolak nama pengguna atau kata laluan SAM.
core-i2p-router-sam-too-old = SAM penghala anda terlalu lama. Vector memerlukan 3.2 atau lebih baharu.
core-i2p-router-speaks-sam-vector = Penghala anda menggunakan SAM { $version }. Vector memerlukan 3.2 atau lebih baharu.
core-i2p-looking = Mencari…
core-i2p-tunnels = Terowong
core-i2p-ready = Sedia
core-i2p-waiting = Menunggu…

## Preparing an image to send.

core-image-svg-images-supported-use = Imej SVG tidak disokong; gunakan PNG, JPEG, GIF atau WebP
core-image-not-image-vector-read = Bukan imej yang dapat dibaca Vector (PNG, JPEG, GIF atau WebP)
core-image-read-strip-metadata = { $format } ini tidak dapat dibaca untuk membuang metadatanya
core-image-x-too-many-pixels = Imej ini { $width }x{ $height }: terlalu banyak piksel untuk dikod semula
core-image-brought-under-kb = Imej ini tidak dapat dikecilkan hingga bawah { $size } KB
core-image-gif-declares-x-canvas = GIF ini mengisytiharkan kanvas { $width }x{ $height }; paling besar 4096x4096

## Finding where to deliver a direct message.

core-inbox-i2p-only-their-inbox = Mod I2P Sahaja dihidupkan, jadi geganti peti masuk mereka dimatikan.
core-inbox-their-inbox-relays-only = Geganti peti masuk mereka hanya dapat dicapai melalui { $network }.
core-inbox-none-their-inbox-relays = Tiada geganti peti masuk mereka yang dapat dicapai pada rangkaian ini.
core-inbox-i2p-only-vector-find = Mod I2P Sahaja dihidupkan, jadi Vector tidak dapat mencari geganti peti masuk mereka.
core-inbox-vector-find-their-inbox = Vector tidak dapat mencari geganti peti masuk mereka pada rangkaian ini.

## Communities, files and messages.

core-app-dms-no-per-message = Mesej terus tiada tempoh luput bagi setiap mesej
core-app-only-own-author-withdraw = Hanya penulisnya sendiri boleh menarik balik reaksi
core-app-empty-image-file = Fail imej kosong
core-app-no-blossom-servers-configured = Tiada pelayan Blossom dikonfigurasikan
core-app-not-vector-invite-link = Bukan pautan jemputan Vector
core-app-community-been-dissolved-invite = Komuniti ini telah dibubarkan — jemputan telah dialih keluar
core-app-npub-hex-pubkey = { $bot } bukan npub atau kunci awam hex
core-app-empty-file = Fail kosong
core-app-community-been-dissolved = Komuniti ini telah dibubarkan
core-app-reacted-message-not-found = Mesej yang direaksi tidak ditemui
core-app-message-not-found-already = Mesej tidak ditemui (sudah dipadam?)
core-app-no-such-channel-community = Tiada saluran sedemikian dalam komuniti ini
core-app-private-channel-no-key = Saluran persendirian ini belum mempunyai kunci (menunggu penghantaran kunci baharu)
core-app-moderation-tools-require-concord = Alat moderasi memerlukan komuniti Concord v2
core-app-policies-require-concord-v2 = Dasar memerlukan komuniti Concord v2
core-app-policy-exceeds-maximum-document = Dasar melebihi saiz dokumen maksimum
core-app-none-relays-answered = Tiada geganti anda yang menjawab
core-app-founding-requires-concord-v2 = Pengasasan semula memerlukan komuniti Concord v2
core-app-kicking-requires-concord-v2 = Menendang memerlukan komuniti Concord v2
core-app-pins-only-available-concord = Semat hanya tersedia dalam komuniti Concord v2
core-app-message-not-pinned = Mesej itu tidak disemat
core-app-pin-carries-no-attachment = Semat ini tidak mempunyai lampiran
core-app-roles-need-concord-v2 = Peranan memerlukan komuniti Concord v2
core-app-new-roles-channel-access = Pada peranan baharu, akses saluran ditetapkan pada saluran
core-app-needs-concord-v2-community = Ini memerlukan komuniti Concord v2
core-app-rescuing-requires-concord-v2 = Menyelamat memerlukan komuniti Concord v2
core-app-community-image-url-refused = URL imej komuniti ditolak: { $error }
core-app-community-image-too-large = Imej komuniti terlalu besar
core-app-community-image-failed-integrity = Imej komuniti gagal semakan integriti
core-app-relay-address = { $relay } bukan alamat geganti
core-app-voice-relay-https-address = { $relay }: geganti suara ialah alamat https://
core-app-most-voice-relays = Paling banyak { $max } geganti suara
core-app-join-leave-messages-go = Mesej sertai dan keluar dihantar ke saluran sembang
core-app-new-members-start-public = Ahli baharu bermula dalam saluran teks atau forum awam
core-app-send-uncompressed-share = { $error }; hantar tanpa mampatan untuk berkongsinya seperti sedia ada
core-app-invalid-nsec = nsec tidak sah: { $error }

## Files kept on this device.

core-media-file-changed-while-being = Fail berubah semasa dialihkan masuk
core-media-keep-file = Tidak dapat menyimpan fail: { $error }

## Web addresses Vector refuses to visit.

core-net-only-http-urls-allowed = Hanya URL HTTP(S) dibenarkan
core-net-private-internal-ip-addresses = Alamat IP persendirian/dalaman tidak dibenarkan
core-net-local-hostnames-not-allowed = Nama hos setempat tidak dibenarkan
core-net-vector-open-local-proxy = Vector tidak dapat membuka proksi setempatnya.
core-net-network-changed = Rangkaian berubah.

## Previews of Nostr posts in a message.

core-embed-not-post-article-video = Bukan rujukan hantaran, artikel atau video
core-embed-not-found-any-relay = Tidak ditemui pada mana-mana geganti
core-embed-repost-say-what-reposted = Hantaran semula ini tidak menyatakan apa yang dihantar semula
core-embed-reposted-post-wasn-found = Hantaran yang dihantar semula tidak ditemui
core-embed-unsupported-nostr-event-kind = Peristiwa Nostr tidak disokong (jenis { $kind })

## Notifications when a message preview is hidden.

core-notify-sent-message = Menghantar mesej
core-notify-sent-you-a-message = Menghantar mesej kepada anda
core-notify-new-message = Mesej baharu
core-notify-received-message = Anda menerima mesej

## Pinned chats.

core-pins-pin-up-chats-unpin = Anda boleh menyemat sehingga { $max } sembang — nyahsemat satu dahulu
core-pins-chat-not-pinned = Sembang itu tidak disemat

## Your profile.

core-profile-relays-one-vector-read = Profil anda pada geganti bukan yang dapat dibaca Vector, jadi ia dibiarkan seperti sedia ada
core-profile-find-profile-relays = Tidak dapat mencari profil anda pada geganti anda
core-profile-read-profile-from-relays = Tidak dapat membaca profil anda daripada geganti anda

## The community rail and its folders.

core-rail-arranged-newer-version-vector = Rel ini disusun oleh versi Vector yang lebih baharu
core-rail-holds-most-folders = Satu rel boleh memuatkan paling banyak { $max } folder
core-rail-no-such-folder = Tiada folder sedemikian
core-rail-no-such-row = Tiada baris sedemikian
core-rail-no-such-community = Tiada komuniti sedemikian

## Downloading files.

core-download-file-exceeds-maximum-download = Fail melebihi saiz muat turun maksimum
core-download-cancelled = Muat turun dibatalkan
core-download-failed-prepare-download = Gagal menyediakan muat turun
core-download-failed-save-download = Gagal menyimpan muat turun

## Disappearing messages.

core-expiry-message-already-expired = Mesej itu sudah luput

## Remote signers.

core-signer-network-changed-try-again = Rangkaian berubah. Cuba lagi.
core-signer-connected-yet = Penandatangan anda belum bersambung.
core-signer-invalid-bunker-url = URL bunker tidak sah: { $error }

## Start menu pins.

core-start-pinned = Itu tidak boleh disemat
core-start-pins-were-arranged-newer = Semat anda disusun oleh Vector yang lebih baharu; kemas kini untuk mengubahnya
core-start-holds-up-pins = Mula boleh memuatkan sehingga { $max } semat

## Settings synced between your devices.

core-sync-archive-full-chats = Arkib penuh ({ $max } sembang)
core-sync-still-syncing-settings-try = Masih menyegerakkan tetapan anda, cuba lagi sebentar nanti
core-sync-list-full-would-no = Senarai ini penuh: ia tidak lagi muat dalam satu peristiwa

## Tor: connecting, bridges and onion services.

core-tor-exit-timed-out-reaching = Keluar Tor tamat masa semasa mencapai pelayan ini.
core-tor-timed-out-building-path = Tor tamat masa semasa membina laluan. Cuba lagi.
core-tor-server-refused-connection-from = Pelayan ini menolak sambungan daripada Tor.
core-tor-no-tor-exit-allows = Tiada keluar Tor yang membenarkan port ini.
core-tor-exit-find-server = Keluar Tor tidak dapat mencari pelayan ini.
core-tor-exit-reach-server = Keluar Tor tidak dapat mencapai pelayan ini.
core-tor-server-closed-connection = Pelayan ini menutup sambungan.
core-tor-relays-busy-try-again = Geganti Tor sibuk. Cuba lagi.
core-tor-onion-service-found = Perkhidmatan onion ini tidak dapat ditemui.
core-tor-onion-service-online-right = Perkhidmatan onion ini tidak dalam talian sekarang.
core-tor-reach-onion-service = Tidak dapat mencapai perkhidmatan onion ini.
core-tor-onion-service-answered-incorrectly = Perkhidmatan onion ini menjawab dengan salah.
core-tor-onion-service-needs-key = Perkhidmatan onion ini memerlukan kunci yang tiada pada Vector.
core-tor-onion-address-valid = Alamat onion itu tidak sah.
core-tor-reach-server = Tor tidak dapat mencapai pelayan ini.
core-tor-needs-data-directories = Tor memerlukan direktori datanya.
core-tor-timed-out-after = Tor tamat masa selepas { $seconds } s.
core-tor-closed-connection = Tor menutup sambungan.
core-tor-program-port-tor = Program pada port ini bukan Tor.
core-tor-refused-vector-connection = Tor menolak sambungan Vector.
core-tor-answered-incorrectly = Tor menjawab dengan salah.
core-tor-exit-policy-refused-connection = Dasar keluar Tor menolak sambungan ini.
core-tor-exit-reach-server-network = Keluar Tor tidak dapat mencapai rangkaian pelayan ini.
core-tor-onion-service-descriptor-invalid = Pemerihal perkhidmatan onion ini tidak sah.
core-tor-waiting-tor-port-open = Menunggu Tor pada port { $port }. Buka Tor Browser atau mulakan tor.
core-tor-waiting-tor-open-tor = Menunggu Tor. Buka Tor Browser atau mulakan tor.
core-tor-vector-built-without-tor = Vector dibina tanpa ciri `tor`.
core-tor-install-via-brew-install = Pasang melalui `brew install obfs4proxy`.
core-tor-install-via-apt-install = Pasang melalui `apt install obfs4proxy` (atau pengurus pakej distro anda).
core-tor-download-obfs4proxy-exe-from = Muat turun `obfs4proxy.exe` daripada torproject.org dan tambahkannya ke PATH.
core-tor-obfs4-supported-android-yet = Obfs4 belum disokong pada Android.
core-tor-install-obfs4proxy-platform-add = Pasang `obfs4proxy` untuk platform anda dan tambahkannya ke PATH.
core-tor-obfs4-bridges-configured-but = Jambatan Obfs4 dikonfigurasikan tetapi `obfs4proxy` (atau `lyrebird`) tidak ditemui. { $hint }
core-tor-not-running = Tor tidak berjalan

## Moving your account to another device.

core-transfer-code-look-right-number = Kod itu nampaknya tidak betul. Ia ialah satu nombor dan tiga perkataan, seperti 7-orbit-lemon-stage.
core-transfer-one-code-words-check = "{ $word }" bukan salah satu perkataan kod. Semak ejaan.
core-transfer-account-no-key-device = Akaun ini tiada kunci pada peranti ini untuk dipindahkan
core-transfer-newer-transfer-replaced-one = Pemindahan yang lebih baharu telah menggantikan yang ini
core-transfer-no-transfer-running = Tiada pemindahan sedang berjalan
core-transfer-codes-match-check-code = Kod tidak sepadan. Semak kod dan cuba lagi.
core-transfer-another-device-tried-use = Peranti lain cuba menggunakan kod ini, jadi pemindahan dihentikan. Mulakan semula dengan kod baharu.
core-transfer-both-devices-signed-new = Kedua-dua peranti telah log masuk. Pada peranti baharu, pilih Log masuk dengan peranti lain pada skrin log masuk.
core-transfer-neither-device-signed-signed = Kedua-dua peranti belum log masuk. Pada peranti anda yang telah log masuk, buka Tetapan dan pilih Log masuk pada peranti lain.
core-transfer-other-device-running-different = Peranti lain menjalankan versi Vector yang berbeza. Kemas kini kedua-duanya dan cuba lagi.
core-transfer-declined-other-device = Pemindahan ditolak pada peranti anda yang lain.
core-transfer-account-arrive-intact-nothing = Akaun tidak tiba dengan sempurna, jadi tiada apa-apa disimpan. Cuba lagi.
core-transfer-number-entered-wrong-too = Nombor dimasukkan salah terlalu banyak kali. Mulakan semula.
core-transfer-something-went-wrong-between = Ada masalah antara kedua-dua peranti. Cuba lagi.
core-transfer-both-devices-same-side = Kedua-dua peranti berada di pihak pemindahan yang sama. Satu mesti telah log masuk dan satu lagi baharu.
core-transfer-the-number-was-entered-wrong-too = Nombor dimasukkan salah terlalu banyak kali pada peranti anda yang lain. Mulakan semula.
core-transfer-other-device-stopped-waiting = Peranti anda yang lain berhenti menunggu. Mulakan semula.
core-transfer-cancelled-other-device = Pemindahan dibatalkan pada peranti anda yang lain.
core-transfer-lost-connection-relays-check = Sambungan ke geganti terputus. Semak sambungan anda dan pastikan jam peranti betul.
core-transfer-nothing-happened-while-transfer = Tiada apa-apa berlaku untuk seketika, jadi pemindahan dihentikan. Mulakan semula apabila anda sedia.
core-transfer-code-expired-start-again = Kod telah tamat tempoh. Mulakan semula untuk mendapatkan yang baharu.
core-transfer-reach-relays-check-connection = Tidak dapat mencapai geganti. Semak sambungan anda dan cuba lagi.

## How Vector connects: networks, addresses and their status.

core-network-valid-server-address = Itu bukan alamat pelayan yang sah.
core-network-enter-b32-i2p-address = Masukkan alamat .b32.i2p.
core-network-enter-onion-address = Masukkan alamat .onion.
core-network-addresses-supported-yet = Alamat { $kind } belum disokong.
core-network-already-running = Satu rangkaian sudah berjalan.
core-network-add-up-8-outproxies = Anda boleh menambah sehingga 8 proksi keluar.
core-network-enter-name-up-32 = Masukkan nama sehingga 32 aksara.
core-network-enter-b32-i2p-i2p = Masukkan alamat .b32.i2p atau .i2p.
core-network-outproxy-already-list = Proksi keluar ini sudah ada dalam senarai.
core-network-keep-one-outproxy-turn = Biarkan satu proksi keluar hidup, atau hidupkan I2P Sahaja.
core-network-save-applies-until-vector = Tidak dapat menyimpan ini. Ia berkuat kuasa sehingga Vector dimulakan semula.
core-network-vector-still-connecting = Vector masih bersambung.
core-network-still-connecting = { $network } masih bersambung.
core-network-cant-reach-tor = Tidak dapat mencapai Tor di 127.0.0.1:{ $port }.
core-network-i2p-name-router-address = Nama I2P ini tiada dalam buku alamat penghala anda. Gunakan alamat .b32.i2p bagi nama itu.
core-network-i2p-address-online-right = Alamat I2P ini tidak dalam talian sekarang.
core-network-outproxy-reach-server = Proksi keluar { $name } tidak dapat mencapai pelayan ini.
core-network-no-outproxy-here-allows = Tiada proksi keluar di sini yang membenarkan port { $port }.
core-network-timed-out = Tamat masa.
core-network-use-wss-ws-i2p = Gunakan wss://, atau ws:// untuk alamat .i2p atau .onion.
core-network-relay-url-must-include = URL geganti mesti mengandungi hos
core-network-server-only-reachable-over = Pelayan ini hanya dapat dicapai melalui { $network }.
core-network-vector-reach-addresses-yet = Vector belum dapat mencapai alamat { $network }.
core-network-i2p-only-server-off = Mod I2P Sahaja dihidupkan, jadi pelayan ini dimatikan.
core-network-i2p-reach-bare-ip = I2P tidak dapat mencapai alamat IP kosong.
core-network-local-addresses-reachable-over = Alamat setempat tidak dapat dicapai melalui I2P.
core-network-blocked = Disekat: { $detail }
core-network-inside = Dalam { $network }
core-network-through-onion-address = Melalui alamat onion
core-network-through-i2p-address = Melalui alamat I2P
core-network-through-tor = Melalui Tor
core-network-through-outproxy = Melalui proksi keluar { $name }
core-network-through-an-outproxy = Melalui proksi keluar
core-network-build-include = Binaan ini tidak menyertakan { $network }.
core-network-look-up-i2p-only = Tidak boleh dicari dalam mod I2P Sahaja.
core-network-relay-no-onion-address = Geganti ini tidak menyenaraikan alamat onion.
core-network-relay-no-i2p-address = Geganti ini tidak menyenaraikan alamat I2P.
core-network-relay-onion-address = Geganti ini menyenaraikan alamat onion.
core-network-relay-i2p-address = Geganti ini menyenaraikan alamat I2P.
core-network-checked-serves = Disemak. Ia menyediakan { $host }.
core-network-address-serve-vector-use = Alamat ini tidak menyediakan { $host }. Vector tidak akan menggunakannya.
core-network-connect-check-address = Sambung ke { $network } untuk menyemak alamat ini.
core-network-server-no-onion-address = Pelayan ini belum mempunyai alamat onion.
core-network-server-no-i2p-address = Pelayan ini belum mempunyai alamat I2P.
core-network-cancelled = Dibatalkan.

## Chat wallpapers.

core-wallpaper-image-too-large-mb = Imej terlalu besar ({ $size } MB). Kertas dinding paling besar { $max } MB.
core-wallpaper-wallpapers-must-image-files = Kertas dinding mestilah fail imej.
core-wallpaper-svg-too-complex-use = SVG itu terlalu kompleks untuk digunakan sebagai kertas dinding.
core-wallpaper-no-wallpaper-preview-publish = Tiada pratonton kertas dinding untuk diterbitkan. Pilih imej dahulu.
core-wallpaper-upload-failed = Muat naik kertas dinding gagal: { $error }
core-wallpaper-send-wallpaper-check-relays = Tidak dapat menghantar kertas dinding. Pastikan geganti yang anda dan kenalan anda kongsi dapat dicapai, kemudian cuba lagi. ({ $error })
core-wallpaper-download-failed = Muat turun kertas dinding gagal: { $error }
core-wallpaper-remove-wallpaper-check-relays = Tidak dapat mengalih keluar kertas dinding. Pastikan geganti yang anda dan kenalan anda kongsi dapat dicapai, kemudian cuba lagi. ({ $error })

## What a Mini App may ask for.

core-permission-read-clipboard = Baca Papan Keratan
core-permission-write-clipboard = Tulis Papan Keratan
core-permission-autoplay-media = Main Media Automatik
core-permission-screen-capture = Tangkapan Skrin
core-permission-midi-devices = Peranti MIDI
core-permission-keep-screen = Kekalkan Skrin Hidup
core-permission-speaker-selection = Pemilihan Pembesar Suara
core-permission-light-sensor = Penderia Cahaya
core-permission-access-microphone-voice-chat = Akses mikrofon anda untuk sembang suara atau rakaman
core-permission-access-camera-video-calls = Akses kamera anda untuk panggilan video atau foto
core-permission-access-device-location = Akses lokasi peranti anda
core-permission-read-text-from-clipboard = Baca teks daripada papan keratan anda
core-permission-copy-text-clipboard = Salin teks ke papan keratan anda
core-permission-enter-fullscreen-mode = Masuk mod skrin penuh
core-permission-automatically-play-audio-video = Main audio dan video secara automatik
core-permission-capture-screen-window = Tangkap skrin atau tetingkap anda
core-permission-connect-midi-instruments-controllers = Sambung ke instrumen dan pengawal MIDI
core-permission-play-video-floating-window = Main video dalam tetingkap terapung
core-permission-prevent-screen-from-sleeping = Halang skrin anda daripada tidur
core-permission-choose-which-speaker-use = Pilih pembesar suara yang digunakan untuk audio
core-permission-detect-device-acceleration-movement = Kesan pecutan dan pergerakan peranti
core-permission-detect-device-rotation-orientation = Kesan putaran dan orientasi peranti
core-permission-access-compass-magnetic-field = Akses data kompas dan medan magnet
core-permission-detect-ambient-light-levels = Kesan tahap cahaya persekitaran
core-permission-connect-bluetooth-devices = Sambung ke peranti Bluetooth
core-permission-camera = Kamera
core-permission-location = Lokasi
core-permission-fullscreen = Skrin penuh
core-permission-accelerometer = Meter pecutan
core-permission-gyroscope = Giroskop
core-permission-magnetometer = Magnetometer
core-permission-bluetooth = Bluetooth

## Mini Apps.

core-miniapp-listing-keeps-app-id = Penyenaraian mengekalkan ID Apl
core-miniapp-only-publisher-edit-listing = Hanya penerbitnya boleh menyunting penyenaraian ini
core-miniapp-realtime-unavailable = Masa nyata tidak tersedia: { $error }
core-miniapp-not-community-channel = Bukan saluran Komuniti
core-miniapp-invalid-mini-app = Apl mini tidak sah: { $error }
core-miniapp-invalid-manifest-too-large = Manifes tidak sah: terlalu besar
core-miniapp-invalid-manifest = Manifes tidak sah: { $error }
core-search-prepare-failed = Gagal menyediakan pertanyaan carian: { $error }
core-search-query-failed = Gagal menjalankan pertanyaan carian: { $error }
core-signer-not-answering = Penandatangan anda tidak menjawab. Pastikan ia dibuka dan dalam talian.
core-signer-undecided = Penandatangan anda tidak mendapat jawapan tepat pada masanya. Luluskan permintaan itu di sana, kemudian cuba lagi.
core-signer-relays-unreachable = Tidak dapat menghubungi mana-mana geganti penandatangan anda. Periksa sambungan anda.
core-signer-declined = Penandatangan anda menolak permintaan ini.
core-signer-dismissed = Penandatangan anda ditutup sebelum memberi jawapan.
core-signer-needs-foreground = Penandatangan anda memerlukan kelulusan anda. Buka Vector dan cuba lagi.
core-signer-missing = Apl penandatangan anda tidak dipasang lagi. Pasang semula, kemudian cuba lagi.
