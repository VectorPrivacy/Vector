### id: machine-drafted, awaiting review by native speakers.

### Vector's British English, the only language built into the app. Every other language
### mirrors these files. A message whose English meaning changes gets a new id.

## Date dividers in the message timeline

day-today = Hari ini
day-yesterday = Kemarin

## Typing

# The chat list's preview line while the other person in a DM is typing.
typing-dm = Sedang mengetik...

# The chat list's preview line while people in a group are typing.
# $count is how many are typing; $first, $second and $third are the first three names
# (empty when there are fewer).
typing-group = { $count ->
    [1] { $first } sedang mengetik...
    [2] { $first } dan { $second } sedang mengetik...
    [3] { $first }, { $second }, dan { $third } sedang mengetik...
   *[other] Beberapa orang sedang mengetik...
}

# The strip above the composer naming who is typing in the open chat. <b> marks a name.
# $count is how many are typing; $first, $second and $third are the first three names
# (empty when there are fewer).
typing-strip = { $count ->
    [1] <b>{ $first }</b> sedang mengetik
    [2] <b>{ $first }</b> dan <b>{ $second }</b> sedang mengetik
    [3] <b>{ $first }</b>, <b>{ $second }</b>, dan <b>{ $third }</b> sedang mengetik
   *[other] Beberapa orang sedang mengetik
}

## Messages shown collapsed, on the button that reveals them

hidden-blocked = Pesan diblokir
hidden-unauthorized = Pengirim tanpa izin
hidden-no-send = Dikirim di tempat yang tidak bisa mereka kirimi
hidden-timed-out = Dikirim saat terkena timeout
# A run of collapsed messages in a row from one blocked person.
hidden-blocked-run = { $count ->
   *[other] { $count } pesan diblokir
}
# On a revealed message, collapsing it again. $what is one of the labels above.
hidden-hide = { $what } · Sembunyikan

## Membership and chat events, as lines in the timeline

# <b> marks who did it; the line opens their profile.
system-left = <b>{ $name }</b> telah keluar
# <b> marks who joined.
system-joined = <b>{ $name }</b> telah bergabung
# $link is the label of the invite link they joined through.
system-joined-via = <b>{ $name }</b> telah bergabung lewat { $link }
# <b> marks who was removed.
system-removed = <b>{ $name }</b> dikeluarkan
# The same event several times in a row shows as one line; $count is how many.
system-wallpaper-changed = { $count ->
    [1] <b>{ $name }</b> mengganti wallpaper
   *[other] <b>{ $name }</b> mengganti wallpaper sebanyak { $count } kali
}
# $count is how many times in a row.
system-wallpaper-removed = { $count ->
    [1] <b>{ $name }</b> menghapus wallpaper
   *[other] <b>{ $name }</b> menghapus wallpaper sebanyak { $count } kali
}
# $count is how many times in a row.
system-pins-modified = { $count ->
    [1] <b>{ $name }</b> mengubah Pin
   *[other] <b>{ $name }</b> mengubah Pin sebanyak { $count } kali
}
# <b> marks who changed a channel's Self-Destruct Timer. $duration is the new timer, like "7 Days".
system-timer-set = <b>{ $name }</b> mengatur Timer Hapus Otomatis ke { $duration }
# <b> marks who turned a channel's Self-Destruct Timer off.
system-timer-off = <b>{ $name }</b> mematikan Timer Hapus Otomatis
# Tooltip on the invite link's label in a join line. $name made the link.
system-via-tip = Tautan undangan dari { $name }

## Why the composer can't send, shown as its placeholder

compose-lock-blocked = Buka blokir untuk mengirim pesan
compose-lock-dissolved = Komunitas ini telah dibubarkan.
compose-lock-no-permission = Kamu tidak dapat mengirim pesan di kanal ini
compose-lock-key-pending = Kunci untuk memposting di sini sedang dalam perjalanan
# $until is a weekday and time, like "Tue 03:15 PM".
compose-lock-timed-out = Kamu terkena timeout hingga { $until }

## What closes the timeline

chat-end-blocked = Diblokir: kamu tidak akan menerima pesan baru dari mereka
chat-end-dissolved = Komunitas ini dibubarkan oleh pemilik.
# $name is the community's name.
chat-end-dissolved-named = { $name } dibubarkan oleh pemilik.

## A chat's wallpaper

wallpaper-remove-title = Hapus wallpaper?
wallpaper-remove-text = Wallpaper akan dihapus dan tema kembali ke bawaan. Perubahan ini disinkronkan ke kontakmu dan perangkat lainmu.
wallpaper-uploading = Mengunggah…
# $percent is how much has gone up, from 1 to 100.
wallpaper-uploading-percent = Mengunggah… { $percent }%

## Blocking someone from a chat

block-user-title = Blokir Pengguna
block-user-text = Yakin ingin memblokir pengguna ini? Kamu tidak akan lagi menerima pesan langsung dari mereka.

## Titles of the popup when a notification setting couldn't be saved

chat-notify-failed = Pengaturan Notifikasi
chat-mute-failed = Bisukan

## Jumping to the first unread message

unread-jump-syncing = Menyinkronkan…
# $percent is how much history has arrived, from 0 to 100.
unread-jump-syncing-percent = Menyinkronkan… { $percent }%
unread-jump-unreachable = Tidak dapat menjangkau pesan pertama yang belum dibaca.

## A custom emoji that didn't load, on clicking it

emoji-unavailable-title = Emoji tidak tersedia
emoji-unavailable-text = Emoji ini tidak dapat dimuat (host mungkin sedang offline, atau file-nya telah dihapus).
# $why is the reason, as the loader gave it.
emoji-unavailable-why = Emoji ini tidak dapat dimuat ({ $why }).

## Blocking and unblocking: the toast once it's done

block-user-done = Pengguna Diblokir
unblock-user-done = Blokir Pengguna Dibuka
unblock-user-title = Buka Blokir Pengguna
# $name is who would be unblocked.
unblock-user-text = Yakin ingin membuka blokir { $name }?
request-accept-failed = Gagal menerima
wallpaper-remove-failed = Wallpaper tidak dihapus
wallpaper-processing = Memproses gambar...
wallpaper-bad-image = Gambar itu tidak dapat digunakan
wallpaper-edit-mode = Mode Edit aktif.
wallpaper-static-title = Hanya wallpaper statis
wallpaper-static-text = Wallpaper Vector tidak beranimasi. Kami mengambil frame pertama dari gambarmu untuk digunakan.
wallpaper-hidden-title = Wallpaper Latar Belakang
# <b> is bold. The path names the switch in Settings.
wallpaper-hidden-text = Wallpapermu sudah diatur. Jika ingin melihatnya, aktifkan <b>Settings → Display → Background Wallpaper</b>.
wallpaper-not-sent = Wallpaper tidak terkirim

## A chat's header

chat-notes = Catatan
chat-notes-subtitle = Catatan Terenkripsi untuk Diri Sendiri
chat-call = Panggil
chat-options = Opsi Chat
chat-menu-self-destruct = Timer Hapus Otomatis
chat-menu-auto-translate = Terjemahkan Otomatis
chat-menu-edit-channel = Edit Kanal
chat-menu-wallpaper-change = Ganti Wallpaper
chat-menu-wallpaper-remove = Hapus Wallpaper

## How long new messages last, in the Self-Destruct Timer menu

self-destruct-permanent = Permanen
# In a Community channel with its own timer: send with the channel's. $duration is how long, like "7 Days".
self-destruct-channel = Timer Kanal ({ $duration })
# $count is how many years.
self-destruct-years = { $count ->
   *[other] { $count } Tahun
}
# $count is how many weeks.
self-destruct-weeks = { $count ->
   *[other] { $count } Minggu
}
# $count is how many days.
self-destruct-days = { $count ->
   *[other] { $count } Hari
}
# $count is how many hours.
self-destruct-hours = { $count ->
   *[other] { $count } Jam
}
# $count is how many minutes.
self-destruct-minutes = { $count ->
   *[other] { $count } Menit
}
# $count is how many seconds.
self-destruct-seconds = { $count ->
   *[other] { $count } Detik
}

## The timeline

# Screen readers name the list of messages by this.
chat-timeline = Pesan
# A date divider. <b> marks the day, like "Today" or "Mon, 3 Nov"; $time is a time of day.
day-divider = <b>{ $day }</b>, { $time }
history-loading = Memuat pesan yang lebih lama…
history-failed = Tidak dapat memuat pesan yang lebih lama
history-retry = Coba Lagi
# The divider above the first unread message. Shown in capitals.
chat-unread-divider = Baru
# The top of a channel's history. $name is the channel's name.
chat-start-channel-title = Selamat datang di #{ $name }
chat-start-channel = Ini adalah awal dari kanal.
chat-start-channel-alone = Ini adalah awal sekali dari kanal, ayo sapa semua! 👋
chat-start-limited = Ini adalah awal dari riwayatmu.
chat-start-notes = Ini adalah awal dari catatanmu.
chat-start-dm = Ini adalah awal dari percakapanmu.
unread-jump-lots = Banyak riwayat belum dibaca: lanjut memuat?
# $count is how many new messages, at most 99.
unread-jump-count = { NUMBER($count) }+ pesan baru

## A message request, above the composer

request-title = Permintaan pesan
request-load-pictures = Terima untuk memuat media & profil
request-load = Terima untuk memuat media
request-block = Blokir
request-accept = Terima
# Reasons a custom emoji didn't load, shown as $why above.
emoji-why-cancelled = Dibatalkan
emoji-why-not-found = Tidak ditemukan
emoji-why-invalid = Gambar tidak valid
emoji-why-too-large = Gambar terlalu besar
emoji-why-no-cache = Tidak ada direktori cache
emoji-why-bad-url = URL emoji tidak valid
emoji-why-integrity = Gambar gagal pemeriksaan integritas
wallpaper-blur = Blur
wallpaper-brightness = Kecerahan

## Who reacted, on hovering a reaction

# $a is who reacted.
react-by-1 = direaksikan oleh { $a }
# $a and $b are who reacted.
react-by-2 = direaksikan oleh { $a } dan { $b }
# $a, $b and $c are who reacted.
react-by-3 = direaksikan oleh { $a }, { $b }, dan { $c }
# $a, $b and $c are the first three who reacted; $count is how many more did.
react-by-more = { $count ->
   *[other] direaksikan oleh { $a }, { $b }, { $c }, dan { $count } lainnya
}
react-details = Klik kanan untuk detail

## The button back to the newest message

jump-present = Ke pesan terbaru
# $count is how many new messages wait below, at most 99.
jump-new = { $count ->
   *[other] { $count } pesan baru
}
jump-new-many = 99+ pesan baru
# A file or text shared from another app waits for the chat it goes to.
share-choose-chat = Pilih chat tujuan penerusan
