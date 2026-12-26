### jv: machine-drafted, awaiting review by native speakers.

day-today = Dina iki

day-yesterday = Wingi

typing-dm = Lagi ngetik...

typing-group = { $count ->
    [1] { $first } lagi ngetik...
    [2] { $first } lan { $second } lagi ngetik...
    [3] { $first }, { $second }, lan { $third } lagi ngetik...
   *[other] Akeh wong lagi ngetik...
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> lagi ngetik
    [2] <b>{ $first }</b> lan <b>{ $second }</b> lagi ngetik
    [3] <b>{ $first }</b>, <b>{ $second }</b> lan <b>{ $third }</b> lagi ngetik
   *[other] Akeh wong lagi ngetik
}

hidden-blocked = Pesen sing diblokir

hidden-unauthorized = Pengirim ora sah

hidden-no-send = Dikirim ing panggonan sing ora bisa kirim

hidden-timed-out = Dikirim nalika kena timeout

hidden-blocked-run = { $count ->
   *[other] { $count } pesen diblokir
}

hidden-hide = { $what } · Delikake

system-left = <b>{ $name }</b> metu

system-joined = <b>{ $name }</b> melu

system-joined-via = <b>{ $name }</b> melu liwat { $link }

system-removed = <b>{ $name }</b> dikeluarake

system-wallpaper-changed = { $count ->
   *[other] <b>{ $name }</b> ngganti wallpaper { $count } kaping
}

system-wallpaper-removed = { $count ->
   *[other] <b>{ $name }</b> mbusak wallpaper { $count } kaping
}

system-pins-modified = { $count ->
   *[other] <b>{ $name }</b> ngowahi Pin { $count } kaping
}

system-timer-set = <b>{ $name }</b> nyetel Timer Ngrusak Dhewe dadi { $duration }

system-timer-off = <b>{ $name }</b> mateni Timer Ngrusak Dhewe

system-via-tip = Link undhangan { $name }

compose-lock-blocked = Bukak blokir kanggo ngirim pesen

compose-lock-dissolved = Komunitas iki wis dibubarake.

compose-lock-no-permission = Kowe ora bisa ngirim pesen ing kanal iki

compose-lock-key-pending = Kunci kanggo ngirim ing kene lagi dikirim

compose-lock-timed-out = Kowe kena timeout nganti { $until }

chat-end-blocked = Diblokir: kowe ora bakal nampa pesen anyar saka dheweke

chat-end-dissolved = Komunitas iki wis dibubarake dening pemilike.

chat-end-dissolved-named = { $name } wis dibubarake dening pemilike.

wallpaper-remove-title = Busak wallpaper?

wallpaper-remove-text = Wallpaper bakal dibusak lan bali menyang tema bawaan. Owah-owahan iki disinkronake menyang kontakmu lan piranti liyane.

wallpaper-uploading = Ngunggah…

wallpaper-uploading-percent = Ngunggah… { $percent }%

block-user-title = Blokir Pangguna

block-user-text = Yakin arep mblokir pangguna iki? Kowe ora bakal nampa DM saka dheweke maneh.

chat-notify-failed = Setelan Kabar

chat-mute-failed = Senyapke

unread-jump-syncing = Nyinkronake…

unread-jump-syncing-percent = Nyinkronake… { $percent }%

unread-jump-unreachable = Ora bisa tekan pesen pisanan sing durung diwaca.

emoji-unavailable-title = Emoji ora kasedhiya

emoji-unavailable-text = Emoji iki ora bisa dimuat (bisa wae host-e offline, utawa berkase wis dibusak).

emoji-unavailable-why = Emoji iki ora bisa dimuat ({ $why }).

block-user-done = Pangguna Diblokir

unblock-user-done = Blokir Pangguna Dibukak

unblock-user-title = Bukak Blokir Pangguna

unblock-user-text = Yakin arep mbukak blokir { $name }?

request-accept-failed = Gagal nampa

wallpaper-remove-failed = Wallpaper ora kabusak

wallpaper-processing = Ngolah gambar...

wallpaper-bad-image = Gambar kuwi ora bisa dienggo

wallpaper-edit-mode = Mode Sunting wis aktif.

wallpaper-static-title = Mung wallpaper statis

wallpaper-static-text = Wallpaper Vector ora obah. Kita njupuk pigura pisanan saka gambarmu kanggo dienggo.

wallpaper-hidden-title = Wallpaper Latar

wallpaper-hidden-text = Wallpapermu wis disetel. Yen pengin ndeleng, aktifake <b>Setelan → Tampilan → Wallpaper Latar</b>.

wallpaper-not-sent = Wallpaper ora kekirim

chat-notes = Cathetan

chat-notes-subtitle = Cathetan Enkripsi kanggo Dhewe

chat-call = Telpon

chat-options = Pilihan Obrolan

chat-menu-self-destruct = Timer Ngrusak Dhewe

chat-menu-auto-translate = Terjemah Otomatis

chat-menu-edit-channel = Sunting Kanal

chat-menu-wallpaper-change = Ganti Wallpaper

chat-menu-wallpaper-remove = Busak Wallpaper

self-destruct-permanent = Permanen

self-destruct-channel = Timer Kanal ({ $duration })

self-destruct-years = { $count } Taun

self-destruct-weeks = { $count ->
   *[other] { $count } Minggu
}

self-destruct-days = { $count ->
   *[other] { $count } Dina
}

self-destruct-hours = { $count ->
   *[other] { $count } Jam
}

self-destruct-minutes = { $count ->
   *[other] { $count } Menit
}

self-destruct-seconds = { $count ->
   *[other] { $count } Detik
}

chat-timeline = Pesen

day-divider = <b>{ $day }</b>, { $time }

history-loading = Mbukak pesen lawas…

history-failed = Ora bisa mbukak pesen lawas

history-retry = Coba Maneh

chat-unread-divider = Anyar

chat-start-channel-title = Sugeng rawuh ing #{ $name }

chat-start-channel = Iki wiwitane kanal.

chat-start-channel-alone = Iki pancen wiwitane kanal, ayo sapa! 👋

chat-start-limited = Iki wiwitane riwayatmu.

chat-start-notes = Iki wiwitane cathetanmu.

chat-start-dm = Iki wiwitane obrolanmu.

unread-jump-lots = Akeh riwayat sing durung diwaca: terusake mbukak?

unread-jump-count = { NUMBER($count) }+ pesen anyar

request-title = Panyuwunan pesen

request-load-pictures = Trima kanggo mbukak media & profil

request-load = Trima kanggo mbukak media

request-block = Blokir

request-accept = Trima

emoji-why-cancelled = Dibatalake

emoji-why-not-found = Ora ketemu

emoji-why-invalid = Gambar ora sah

emoji-why-too-large = Gambar kegedhen

emoji-why-no-cache = Ora ana direktori cache

emoji-why-bad-url = URL emoji ora sah

emoji-why-integrity = Gambar ora lulus pamriksa integritas

wallpaper-blur = Burem

wallpaper-brightness = Padhang

react-by-1 = direaksi { $a }

react-by-2 = direaksi { $a } lan { $b }

react-by-3 = direaksi { $a }, { $b }, lan { $c }

react-by-more = { $count ->
   *[other] direaksi { $a }, { $b }, { $c }, lan { $count } liyane
}

react-details = Klik tengen kanggo rincian

jump-present = Mlumpat menyang pesen paling anyar

jump-new = { $count ->
   *[other] { $count } pesen anyar
}

jump-new-many = 99+ pesen anyar

share-choose-chat = Pilih obrolan kanggo diterusake
