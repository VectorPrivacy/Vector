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
   *[other] { $count } orang sedang mengetik
}
doing-recording = <b>{ $name }</b> sedang merekam pesan suara
doing-recording-short = <b>{ $name }</b> sedang merekam
doing-sending-file = <b>{ $name }</b> sedang mengirim file
doing-sending-image = <b>{ $name }</b> sedang mengirim gambar
doing-sending-video = <b>{ $name }</b> sedang mengirim video
doing-sending-audio = <b>{ $name }</b> sedang mengirim file audio
doing-sending-voice = <b>{ $name }</b> sedang mengirim pesan suara
doing-and-others = { $said }, { $count ->
   *[other] { $count } lainnya sedang mengetik
}
doing-as-yapping = <b>{ $name }</b> lagi ngoceh
doing-as-scribing = <b>{ $name }</b> lagi nulis kitab
doing-as-pondering = <b>{ $name }</b> lagi merenung
doing-as-waffling = <b>{ $name }</b> lagi ngalor-ngidul
doing-as-spilling-tea = <b>{ $name }</b> lagi spill the tea
doing-as-ranting = <b>{ $name }</b> lagi ngomel
doing-as-cooking = <b>{ $name }</b> lagi masak
doing-as-scheming = <b>{ $name }</b> lagi bersiasat
doing-as-strongly-debating = <b>{ $name }</b> lagi debat sengit
doing-as-daydreaming = <b>{ $name }</b> lagi melamun
doing-as-overthinking = <b>{ $name }</b> lagi overthinking
doing-as-typing-with-paws = <b>{ $name }</b> mengetik pakai cakar
doing-words-typing = mengetik
doing-words-yapping = ngoceh
doing-words-scribing = nulis kitab
doing-words-pondering = merenung
doing-words-waffling = ngalor-ngidul
doing-words-spilling-tea = spill the tea
doing-words-ranting = ngomel
doing-words-cooking = masak
doing-words-scheming = bersiasat
doing-words-strongly-debating = debat sengit
doing-words-daydreaming = melamun
doing-words-overthinking = overthinking
doing-words-typing-with-paws = mengetik pakai cakar
doing-own-hint = merancang balas dendam
doing-preview-recording = Sedang merekam pesan suara...
doing-preview-file = Sedang mengirim file...
doing-preview-image = Sedang mengirim gambar...
doing-preview-video = Sedang mengirim video...
doing-preview-audio = Sedang mengirim file audio...
doing-preview-voice = Sedang mengirim pesan suara...

## Messages shown collapsed, on the button that reveals them

hidden-blocked = Pesan diblokir
hidden-unauthorized = Pengirim tanpa izin
hidden-no-send = Dikirim di tempat yang tidak diizinkan untuknya
hidden-timed-out = Dikirim saat terkena timeout
# A run of collapsed messages in a row from one blocked person.
hidden-blocked-run = { $count } pesan diblokir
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
   *[other] <b>{ $name }</b> mengganti wallpaper { $count } kali
}
# $count is how many times in a row.
system-wallpaper-removed = { $count ->
    [1] <b>{ $name }</b> menghapus wallpaper
   *[other] <b>{ $name }</b> menghapus wallpaper { $count } kali
}
# $count is how many times in a row.
system-pins-modified = { $count ->
    [1] <b>{ $name }</b> mengubah pesan tersemat
   *[other] <b>{ $name }</b> mengubah pesan tersemat { $count } kali
}
system-hide-title = { $count ->
    [1] Sembunyikan pesan sistem ini?
   *[other] Sembunyikan { $count } pesan sistem ini?
}
system-hide-text = Pesan sistem ini akan disembunyikan selamanya untuk semua orang di komunitas. Tindakan ini tidak bisa dibatalkan.
# <b> marks who changed a channel's Self-Destruct Timer. $duration is the new timer, like "7 Days".
system-timer-set = <b>{ $name }</b> mengatur timer hapus otomatis ke { $duration }
# <b> marks who turned a channel's Self-Destruct Timer off.
system-timer-off = <b>{ $name }</b> mematikan timer hapus otomatis
# Tooltip on the invite link's label in a join line. $name made the link.
system-via-tip = tautan undangan dari { $name }

## Why the composer can't send, shown as its placeholder

compose-lock-blocked = Buka blokir untuk mengirim pesan
compose-lock-dissolved = Komunitas ini sudah dibubarkan.
compose-lock-no-permission = Kamu tidak bisa mengirim pesan di kanal ini
compose-lock-key-pending = Kuncimu untuk memposting di sini sedang dikirim
# $until is a weekday and time, like "Tue 03:15 PM".
compose-lock-timed-out = Kamu terkena timeout hingga { $until }

## What closes the timeline

chat-end-blocked = Diblokir: kamu tidak akan menerima pesan baru darinya
chat-end-dissolved = Komunitas ini dibubarkan oleh pemiliknya.
# $name is the community's name.
chat-end-dissolved-named = { $name } dibubarkan oleh pemiliknya.

## A chat's wallpaper

wallpaper-remove-title = Hapus wallpaper?
wallpaper-remove-text = Wallpaper akan dihapus dan tampilannya kembali ke tema bawaan. Perubahan ini juga berlaku untuk kontakmu dan perangkatmu yang lain.
wallpaper-uploading = Mengunggah…
# $percent is how much has gone up, from 1 to 100.
wallpaper-uploading-percent = Mengunggah… { $percent }%

## Blocking someone from a chat

block-user-title = Blokir pengguna
block-user-text = Yakin ingin memblokir pengguna ini? Kamu tidak akan menerima pesan langsung darinya lagi.

## Titles of the popup when a notification setting couldn't be saved

chat-notify-failed = Pengaturan notifikasi
chat-mute-failed = Bisukan

## Jumping to the first unread message

unread-jump-syncing = Menyinkronkan…
# $percent is how much history has arrived, from 0 to 100.
unread-jump-syncing-percent = Menyinkronkan… { $percent }%
unread-jump-unreachable = Tidak bisa membuka pesan pertama yang belum dibaca.

## A custom emoji that didn't load, on clicking it

emoji-unavailable-title = Emoji tidak tersedia
emoji-unavailable-text = Emoji ini tidak bisa dimuat (mungkin servernya sedang offline, atau file-nya sudah dihapus).
# $why is the reason, as the loader gave it.
emoji-unavailable-why = Emoji ini tidak bisa dimuat ({ $why }).

## Blocking and unblocking: the toast once it's done

block-user-done = Pengguna diblokir
unblock-user-done = Blokir pengguna dibuka
unblock-user-title = Buka blokir pengguna
# $name is who would be unblocked.
unblock-user-text = Yakin ingin membuka blokir { $name }?
request-accept-failed = Gagal menerima
wallpaper-remove-failed = Wallpaper gagal dihapus
self-destruct-share-failed = Timer hapus otomatis tidak diubah
self-destruct-unshared = Pesan terbaru { $name } tidak diatur untuk menghilang. Mungkin aplikasinya belum mendukung timer ini.
wallpaper-processing = Memproses gambar...
wallpaper-bad-image = Gambar itu tidak bisa dipakai
wallpaper-edit-mode = Mode edit aktif.
wallpaper-static-title = Hanya wallpaper diam
wallpaper-static-text = Wallpaper Vector tidak bisa bergerak, jadi yang dipakai adalah frame pertama gambarmu.
wallpaper-hidden-title = Wallpaper latar belakang
# <b> is bold. The path names the switch in Settings.
wallpaper-hidden-text = Wallpaper sudah dipasang. Agar terlihat, aktifkan <b>Pengaturan → Tampilan → Wallpaper latar belakang</b>.
wallpaper-not-sent = Wallpaper gagal dikirim

## A chat's header

chat-notes = Catatan
chat-notes-subtitle = Catatan terenkripsi untuk diri sendiri
chat-call = Telepon
chat-options = Opsi obrolan
chat-menu-self-destruct = Timer hapus otomatis
chat-menu-auto-translate = Terjemahkan otomatis
chat-menu-edit-channel = Edit kanal
chat-menu-wallpaper-change = Ganti wallpaper
chat-menu-wallpaper-remove = Hapus wallpaper

## How long new messages last, in the Self-Destruct Timer menu

self-destruct-permanent = Permanen
# In a Community channel with its own timer: send with the channel's. $duration is how long, like "7 Days".
self-destruct-channel = Timer kanal ({ $duration })
# $count is how many years.
self-destruct-years = { $count } tahun
# $count is how many weeks.
self-destruct-weeks = { $count } minggu
# $count is how many days.
self-destruct-days = { $count } hari
# $count is how many hours.
self-destruct-hours = { $count } jam
# $count is how many minutes.
self-destruct-minutes = { $count } menit
# $count is how many seconds.
self-destruct-seconds = { $count } detik

## The timeline

# Screen readers name the list of messages by this.
chat-timeline = Pesan
# A date divider. <b> marks the day, like "Today" or "Mon, 3 Nov"; $time is a time of day.
day-divider = <b>{ $day }</b>, { $time }
history-loading = Memuat pesan yang lebih lama…
history-failed = Tidak bisa memuat pesan yang lebih lama
history-retry = Coba lagi
# The divider above the first unread message. Shown in capitals.
chat-unread-divider = Baru
# The top of a channel's history. $name is the channel's name.
chat-start-channel-title = Selamat datang di #{ $name }
chat-start-channel = Kanal ini dimulai di sini.
chat-start-channel-alone = Di sinilah kanal ini bermula. Ayo, sapa semuanya! 👋
chat-start-limited = Riwayat pesanmu dimulai di sini.
chat-start-notes = Catatanmu dimulai di sini.
chat-start-dm = Percakapan kalian dimulai di sini.
unread-jump-lots = Masih banyak pesan yang belum dibaca. Lanjut memuat?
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
emoji-why-no-cache = Folder cache tidak ada
emoji-why-bad-url = URL emoji tidak valid
emoji-why-integrity = Gambarnya rusak atau sudah diubah
wallpaper-blur = Blur
wallpaper-brightness = Kecerahan

## Who reacted, on hovering a reaction

# $a is who reacted.
react-by-1 = diberi reaksi oleh { $a }
# $a and $b are who reacted.
react-by-2 = diberi reaksi oleh { $a } dan { $b }
# $a, $b and $c are who reacted.
react-by-3 = diberi reaksi oleh { $a }, { $b }, dan { $c }
# $a, $b and $c are the first three who reacted; $count is how many more did.
react-by-more = diberi reaksi oleh { $a }, { $b }, { $c }, dan { $count } lainnya
react-details = Klik kanan untuk detail

## The button back to the newest message

jump-present = Ke pesan terbaru
# $count is how many new messages wait below, at most 99.
jump-new = { $count } pesan baru
jump-new-many = 99+ pesan baru
# A file or text shared from another app waits for the chat it goes to.
share-choose-chat = Pilih obrolan tujuan
