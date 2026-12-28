### ms: machine-drafted, awaiting review by native speakers.

day-today = Hari ini
day-yesterday = Semalam

typing-dm = Menaip...

typing-group = { $count ->
    [1] { $first } sedang menaip...
    [2] { $first } dan { $second } sedang menaip...
    [3] { $first }, { $second } dan { $third } sedang menaip...
   *[other] Beberapa orang sedang menaip...
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> sedang menaip
    [2] <b>{ $first }</b> dan <b>{ $second }</b> sedang menaip
    [3] <b>{ $first }</b>, <b>{ $second }</b> dan <b>{ $third }</b> sedang menaip
   *[other] { $count } orang sedang menaip
}
doing-recording = <b>{ $name }</b> sedang merakam mesej suara
doing-recording-short = <b>{ $name }</b> sedang merakam
doing-sending-file = <b>{ $name }</b> sedang menghantar fail
doing-sending-image = <b>{ $name }</b> sedang menghantar gambar
doing-sending-video = <b>{ $name }</b> sedang menghantar video
doing-sending-audio = <b>{ $name }</b> sedang menghantar fail audio
doing-sending-voice = <b>{ $name }</b> sedang menghantar mesej suara
doing-and-others = { $said }, { $count ->
   *[other] { $count } lagi sedang menaip
}
doing-as-yapping = <b>{ $name }</b> tengah berceloteh
doing-as-scribing = <b>{ $name }</b> tengah mencoret
doing-as-pondering = <b>{ $name }</b> tengah termenung
doing-as-waffling = <b>{ $name }</b> tengah merepek
doing-as-spilling-tea = <b>{ $name }</b> bawa gosip
doing-as-ranting = <b>{ $name }</b> tengah membebel
doing-as-cooking = <b>{ $name }</b> tengah masak
doing-as-scheming = <b>{ $name }</b> ada rancangan
doing-as-strongly-debating = <b>{ $name }</b> berdebat hebat
doing-as-daydreaming = <b>{ $name }</b> berangan
doing-as-overthinking = <b>{ $name }</b> fikir lebih
doing-as-typing-with-paws = <b>{ $name }</b> taip guna kaki
doing-words-typing = menaip
doing-words-yapping = berceloteh
doing-words-scribing = mencoret
doing-words-pondering = termenung
doing-words-waffling = merepek
doing-words-spilling-tea = bawa gosip
doing-words-ranting = membebel
doing-words-cooking = tengah masak
doing-words-scheming = ada rancangan
doing-words-strongly-debating = berdebat hebat
doing-words-daydreaming = berangan
doing-words-overthinking = fikir lebih
doing-words-typing-with-paws = taip guna kaki
doing-own-hint = rancang balas dendam
doing-preview-recording = Merakam mesej suara...
doing-preview-file = Menghantar fail...
doing-preview-image = Menghantar gambar...
doing-preview-video = Menghantar video...
doing-preview-audio = Menghantar fail audio...
doing-preview-voice = Menghantar mesej suara...

hidden-blocked = Mesej disekat
hidden-unauthorized = Penghantar tanpa kebenaran
hidden-no-send = Dihantar di tempat yang mereka tidak boleh menghantar
hidden-timed-out = Dihantar semasa timeout
hidden-blocked-run = { $count ->
   *[other] { $count } mesej disekat
}
hidden-hide = { $what } · Sembunyikan

system-left = <b>{ $name }</b> telah keluar
system-joined = <b>{ $name }</b> telah menyertai
system-joined-via = <b>{ $name }</b> telah menyertai melalui { $link }
system-removed = <b>{ $name }</b> telah dikeluarkan
system-wallpaper-changed = { $count ->
    [one] <b>{ $name }</b> menukar kertas dinding
   *[other] <b>{ $name }</b> menukar kertas dinding sebanyak { $count } kali
}
system-wallpaper-removed = { $count ->
    [one] <b>{ $name }</b> mengalih keluar kertas dinding
   *[other] <b>{ $name }</b> mengalih keluar kertas dinding sebanyak { $count } kali
}
system-pins-modified = { $count ->
    [one] <b>{ $name }</b> mengubah suai Semat
   *[other] <b>{ $name }</b> mengubah suai Semat sebanyak { $count } kali
}
system-hide-title = { $count ->
   *[other] Sembunyikan { $count } mesej sistem ini?
}
system-hide-text = { $count ->
   *[other] Sembunyikan mesej sistem ini secara kekal untuk semua orang dalam komuniti. Tindakan ini tidak boleh dibuat asal.
}
system-timer-set = <b>{ $name }</b> menetapkan Pemasa musnah sendiri kepada { $duration }
system-timer-off = <b>{ $name }</b> mematikan Pemasa musnah sendiri
system-via-tip = Pautan jemputan { $name }

compose-lock-blocked = Nyahsekat untuk menghantar mesej
compose-lock-dissolved = Komuniti ini telah dibubarkan.
compose-lock-no-permission = Anda tidak boleh menghantar mesej dalam saluran ini
compose-lock-key-pending = Kunci anda untuk menghantar di sini sedang dalam perjalanan
compose-lock-timed-out = Anda dikenakan timeout sehingga { $until }

chat-end-blocked = Disekat: anda tidak akan menerima mesej baharu daripada mereka
chat-end-dissolved = Komuniti ini telah dibubarkan oleh pemilik.
chat-end-dissolved-named = { $name } telah dibubarkan oleh pemilik.

wallpaper-remove-title = Alih keluar kertas dinding?
wallpaper-remove-text = Ini akan mengalih keluar kertas dinding dan kembali kepada tema lalai. Perubahan ini disegerakkan ke kenalan dan peranti anda yang lain.
wallpaper-uploading = Memuat naik…
wallpaper-uploading-percent = Memuat naik… { $percent }%

block-user-title = Sekat pengguna
block-user-text = Adakah anda pasti mahu menyekat pengguna ini? Anda tidak lagi akan menerima mesej terus daripada mereka.

chat-notify-failed = Tetapan pemberitahuan
chat-mute-failed = Senyapkan

unread-jump-syncing = Menyegerak…
unread-jump-syncing-percent = Menyegerak… { $percent }%
unread-jump-unreachable = Tidak dapat mencapai mesej pertama yang belum dibaca.

emoji-unavailable-title = Emoji tidak tersedia
emoji-unavailable-text = Emoji ini tidak dapat dimuatkan (hos mungkin di luar talian, atau fail telah dialih keluar).
emoji-unavailable-why = Emoji ini tidak dapat dimuatkan ({ $why }).

block-user-done = Pengguna disekat
unblock-user-done = Sekatan pengguna dinyahkan
unblock-user-title = Nyahsekat pengguna
unblock-user-text = Adakah anda pasti mahu menyahsekat { $name }?
request-accept-failed = Gagal menerima
wallpaper-remove-failed = Kertas dinding tidak dialih keluar
self-destruct-share-failed = Pemasa pemusnahan diri tidak diubah
self-destruct-unshared = Mesej terbaru { $name } tidak ditetapkan untuk hilang. Apl mereka mungkin belum berkongsi pemasa.
wallpaper-processing = Memproses imej...
wallpaper-bad-image = Tidak dapat menggunakan imej itu
wallpaper-edit-mode = Mod Sunting didayakan.
wallpaper-static-title = Kertas dinding statik sahaja
wallpaper-static-text = Kertas dinding Vector tidak beranimasi. Kami mengambil bingkai pertama imej anda untuk digunakan.
wallpaper-hidden-title = Kertas dinding latar
wallpaper-hidden-text = Kertas dinding anda telah ditetapkan. Jika anda mahu melihatnya, sila dayakan <b>Tetapan → Paparan → Kertas dinding latar</b>.
wallpaper-not-sent = Kertas dinding tidak dihantar

chat-notes = Nota
chat-notes-subtitle = Nota peribadi yang disulitkan
chat-call = Panggil
chat-options = Pilihan sembang
chat-menu-self-destruct = Pemasa musnah sendiri
chat-menu-auto-translate = Terjemah automatik
chat-menu-edit-channel = Edit saluran
chat-menu-wallpaper-change = Tukar kertas dinding
chat-menu-wallpaper-remove = Alih keluar kertas dinding

self-destruct-permanent = Kekal
self-destruct-channel = Pemasa saluran ({ $duration })
self-destruct-years = { $count ->
   *[other] { $count } tahun
}
self-destruct-weeks = { $count ->
   *[other] { $count } minggu
}
self-destruct-days = { $count ->
   *[other] { $count } hari
}
self-destruct-hours = { $count ->
   *[other] { $count } jam
}
self-destruct-minutes = { $count ->
   *[other] { $count } minit
}
self-destruct-seconds = { $count ->
   *[other] { $count } saat
}

chat-timeline = Mesej
day-divider = <b>{ $day }</b>, { $time }
history-loading = Memuatkan mesej lebih lama…
history-failed = Tidak dapat memuatkan mesej lebih lama
history-retry = Cuba lagi
chat-unread-divider = Baharu
chat-start-channel-title = Selamat datang ke #{ $name }
chat-start-channel = Ini ialah permulaan saluran.
chat-start-channel-alone = Ini ialah permulaan saluran, ucaplah salam! 👋
chat-start-limited = Ini ialah permulaan sejarah anda.
chat-start-notes = Ini ialah permulaan nota anda.
chat-start-dm = Ini ialah permulaan perbualan anda.
unread-jump-lots = Banyak sejarah belum dibaca: teruskan memuatkan?
unread-jump-count = { NUMBER($count) }+ mesej baharu

request-title = Permintaan mesej
request-load-pictures = Terima untuk memuatkan media & profil
request-load = Terima untuk memuatkan media
request-block = Sekat
request-accept = Terima
emoji-why-cancelled = Dibatalkan
emoji-why-not-found = Tidak ditemui
emoji-why-invalid = Imej tidak sah
emoji-why-too-large = Imej terlalu besar
emoji-why-no-cache = Tiada direktori cache
emoji-why-bad-url = URL emoji tidak sah
emoji-why-integrity = Imej gagal semakan integriti
wallpaper-blur = Kabur
wallpaper-brightness = Kecerahan

react-by-1 = bereaksi oleh { $a }
react-by-2 = bereaksi oleh { $a } dan { $b }
react-by-3 = bereaksi oleh { $a }, { $b } dan { $c }
react-by-more = { $count ->
   *[other] bereaksi oleh { $a }, { $b }, { $c } dan { $count } yang lain
}
react-details = Klik kanan untuk butiran

jump-present = Lompat ke terkini
jump-new = { $count ->
   *[other] { $count } mesej baharu
}
jump-new-many = 99+ mesej baharu
share-choose-chat = Pilih sembang untuk dihantar
