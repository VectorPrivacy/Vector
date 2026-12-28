### az: machine-drafted, awaiting review by native speakers.

day-today = Bu gün

day-yesterday = Dünən

typing-dm = Yazır…

typing-group = { $count ->
    [1] { $first } yazır…
    [2] { $first } və { $second } yazır…
    [3] { $first }, { $second } və { $third } yazır…
   *[other] Bir neçə nəfər yazır…
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> yazır
    [2] <b>{ $first }</b> və <b>{ $second }</b> yazır
    [3] <b>{ $first }</b>, <b>{ $second }</b> və <b>{ $third }</b> yazır
   *[other] { $count } nəfər yazır
}
doing-recording = <b>{ $name }</b> səsli mesaj yazır
doing-recording-short = <b>{ $name }</b> səs yazır
doing-sending-file = <b>{ $name }</b> fayl göndərir
doing-sending-image = <b>{ $name }</b> şəkil göndərir
doing-sending-video = <b>{ $name }</b> video göndərir
doing-sending-audio = <b>{ $name }</b> audio fayl göndərir
doing-sending-voice = <b>{ $name }</b> səsli mesaj göndərir
doing-and-others = { $said }, { $count ->
    [one] daha { $count } nəfər yazır
   *[other] daha { $count } nəfər yazır
}
doing-as-yapping = <b>{ $name }</b> çərənləyir
doing-as-scribing = <b>{ $name }</b> qələmə alır
doing-as-pondering = <b>{ $name }</b> dərin düşünür
doing-as-waffling = <b>{ $name }</b> sözü uzadır
doing-as-spilling-tea = <b>{ $name }</b> qeybət edir
doing-as-ranting = <b>{ $name }</b> deyinir
doing-as-cooking = <b>{ $name }</b> nəsə bişirir
doing-as-scheming = <b>{ $name }</b> plan qurur
doing-as-strongly-debating = <b>{ $name }</b> qızğın mübahisə edir
doing-as-daydreaming = <b>{ $name }</b> xəyala dalıb
doing-as-overthinking = <b>{ $name }</b> çox götür-qoy edir
doing-as-typing-with-paws = <b>{ $name }</b> pəncə ilə yazır
doing-words-typing = yazır
doing-words-yapping = çərənləyir
doing-words-scribing = qələmə alır
doing-words-pondering = dərin düşünür
doing-words-waffling = sözü uzadır
doing-words-spilling-tea = qeybət edir
doing-words-ranting = deyinir
doing-words-cooking = nəsə bişirir
doing-words-scheming = plan qurur
doing-words-strongly-debating = qızğın mübahisə edir
doing-words-daydreaming = xəyala dalıb
doing-words-overthinking = çox götür-qoy edir
doing-words-typing-with-paws = pəncə ilə yazır
doing-own-hint = intiqam planı qurur
doing-preview-recording = Səsli mesaj yazılır...
doing-preview-file = Fayl göndərilir...
doing-preview-image = Şəkil göndərilir...
doing-preview-video = Video göndərilir...
doing-preview-audio = Audio fayl göndərilir...
doing-preview-voice = Səsli mesaj göndərilir...

hidden-blocked = Bloklanmış mesaj

hidden-unauthorized = Yazmağa icazəsi olmayan müəllif

hidden-no-send = Müəllifin yaza bilmədiyi yerdə göndərilib

hidden-timed-out = Taymaut zamanı göndərilib

hidden-blocked-run = { $count ->
    [one] { $count } bloklanmış mesaj
   *[other] { $count } bloklanmış mesaj
}

hidden-hide = { $what } · Gizlət

system-left = <b>{ $name }</b> ayrıldı

system-joined = <b>{ $name }</b> qoşuldu

system-joined-via = <b>{ $name }</b> qoşuldu, dəvət linki: { $link }

system-removed = <b>{ $name }</b> çıxarıldı

system-wallpaper-changed = { $count ->
    [one] <b>{ $name }</b> divar kağızını dəyişdi
   *[other] <b>{ $name }</b> divar kağızını { $count } dəfə dəyişdi
}

system-wallpaper-removed = { $count ->
    [one] <b>{ $name }</b> divar kağızını sildi
   *[other] <b>{ $name }</b> divar kağızını { $count } dəfə sildi
}

system-pins-modified = { $count ->
    [one] <b>{ $name }</b> sancaqlanmış mesajları dəyişdi
   *[other] <b>{ $name }</b> sancaqlanmış mesajları { $count } dəfə dəyişdi
}

system-hide-title = { $count ->
    [one] Bu sistem mesajı gizlədilsin?
   *[other] Bu { $count } sistem mesajı gizlədilsin?
}

system-hide-text = { $count ->
    [one] Bu sistem mesajı icmadakı hər kəs üçün həmişəlik gizlədiləcək. Bunu geri qaytarmaq mümkün deyil.
   *[other] Bu sistem mesajları icmadakı hər kəs üçün həmişəlik gizlədiləcək. Bunu geri qaytarmaq mümkün deyil.
}

system-timer-set = <b>{ $name }</b> özünü silmə taymerini qurdu: { $duration }

system-timer-off = <b>{ $name }</b> özünü silmə taymerini söndürdü

system-via-tip = Dəvət linkinin sahibi: { $name }

compose-lock-blocked = Mesaj göndərmək üçün blokdan çıxarın

compose-lock-dissolved = Bu icma ləğv edilib.

compose-lock-no-permission = Bu kanalda mesaj göndərə bilməzsiniz

compose-lock-key-pending = Burada yazmaq üçün açarınız yoldadır

compose-lock-timed-out = Sizə taymaut verilib. Bitmə vaxtı: { $until }

chat-end-blocked = Bloklanıb: bu istifadəçidən yeni mesaj almayacaqsınız

chat-end-dissolved = Bu icmanı sahibi ləğv edib.

chat-end-dissolved-named = { $name } icmasını sahibi ləğv edib.

wallpaper-remove-title = Divar kağızı silinsin?

wallpaper-remove-text = Divar kağızı silinəcək və standart tema qayıdacaq. Dəyişiklik həmsöhbətinizdə və digər cihazlarınızda da görünəcək.

wallpaper-uploading = Yüklənir…

wallpaper-uploading-percent = Yüklənir… { $percent }%

block-user-title = İstifadəçini blokla

block-user-text = Bu istifadəçini bloklamaq istədiyinizə əminsiniz? Ondan daha şəxsi mesaj almayacaqsınız.

chat-notify-failed = Bildiriş ayarları

chat-mute-failed = Səssizə al

unread-jump-syncing = Sinxronlaşdırılır…

unread-jump-syncing-percent = Sinxronlaşdırılır… { $percent }%

unread-jump-unreachable = İlk oxunmamış mesaja keçmək mümkün olmadı.

emoji-unavailable-title = Emoji əlçatan deyil

emoji-unavailable-text = Bu emojini yükləmək mümkün olmadı (server oflayn ola bilər və ya fayl silinib).

emoji-unavailable-why = Bu emojini yükləmək mümkün olmadı ({ $why }).

block-user-done = İstifadəçi bloklandı

unblock-user-done = İstifadəçi blokdan çıxarıldı

unblock-user-title = İstifadəçini blokdan çıxar

unblock-user-text = { $name } adlı istifadəçini blokdan çıxarmaq istədiyinizə əminsiniz?

request-accept-failed = Qəbul etmək mümkün olmadı

wallpaper-remove-failed = Divar kağızı silinmədi

wallpaper-processing = Şəkil emal olunur…

wallpaper-bad-image = Bu şəkildən istifadə etmək mümkün olmadı

wallpaper-edit-mode = Redaktə rejimi aktivdir.

wallpaper-static-title = Yalnız hərəkətsiz divar kağızları

wallpaper-static-text = Vector-da divar kağızları animasiyalı olmur. Bunun əvəzinə şəklinizin ilk kadrını götürdük.

wallpaper-hidden-title = Divar kağızı

wallpaper-hidden-text = Divar kağızınız təyin edildi. Onu görmək istəyirsinizsə, <b>Ayarlar → Ekran → Divar kağızı</b> seçimini aktiv edin.

wallpaper-not-sent = Divar kağızı göndərilmədi

chat-notes = Qeydlər

chat-notes-subtitle = Özünüzə şifrələnmiş qeydlər

chat-call = Zəng et

chat-options = Söhbət seçimləri

chat-menu-self-destruct = Özünü silmə taymeri

chat-menu-auto-translate = Avtomatik tərcümə

chat-menu-edit-channel = Kanalı redaktə et

chat-menu-wallpaper-change = Divar kağızını dəyiş

chat-menu-wallpaper-remove = Divar kağızını sil

self-destruct-permanent = Həmişəlik

self-destruct-channel = Kanalın taymeri ({ $duration })

self-destruct-years = { $count ->
    [one] { $count } il
   *[other] { $count } il
}

self-destruct-weeks = { $count ->
    [one] { $count } həftə
   *[other] { $count } həftə
}

self-destruct-days = { $count ->
    [one] { $count } gün
   *[other] { $count } gün
}

self-destruct-hours = { $count ->
    [one] { $count } saat
   *[other] { $count } saat
}

self-destruct-minutes = { $count ->
    [one] { $count } dəqiqə
   *[other] { $count } dəqiqə
}

self-destruct-seconds = { $count ->
    [one] { $count } saniyə
   *[other] { $count } saniyə
}

chat-timeline = Mesajlar

day-divider = <b>{ $day }</b>, { $time }

history-loading = Köhnə mesajlar yüklənir…

history-failed = Köhnə mesajları yükləmək mümkün olmadı

history-retry = Yenidən cəhd et

chat-unread-divider = Yeni

chat-start-channel-title = #{ $name } kanalına xoş gəldiniz

chat-start-channel = Kanal buradan başlayır.

chat-start-channel-alone = Kanal məhz buradan başlayır, ilk salamı siz verin! 👋

chat-start-limited = Tarixçəniz buradan başlayır.

chat-start-notes = Qeydləriniz buradan başlayır.

chat-start-dm = Yazışmanız buradan başlayır.

unread-jump-lots = Oxunmamış mesaj çoxdur. Yükləmə davam etsin?

unread-jump-count = { NUMBER($count) }+ yeni mesaj

request-title = Mesaj sorğusu

request-load-pictures = Medianı və profili yükləmək üçün qəbul edin

request-load = Medianı yükləmək üçün qəbul edin

request-block = Blokla

request-accept = Qəbul et

emoji-why-cancelled = Ləğv edildi

emoji-why-not-found = Tapılmadı

emoji-why-invalid = Yararsız şəkil

emoji-why-too-large = Şəkil çox böyükdür

emoji-why-no-cache = Keş qovluğu yoxdur

emoji-why-bad-url = Emojinin URL ünvanı yanlışdır

emoji-why-integrity = Şəkil bütövlük yoxlamasından keçmədi

wallpaper-blur = Bulanıqlıq

wallpaper-brightness = Parlaqlıq

react-by-1 = reaksiya bildirdi: { $a }

react-by-2 = reaksiya bildirdi: { $a } və { $b }

react-by-3 = reaksiya bildirdi: { $a }, { $b } və { $c }

react-by-more = { $count ->
    [one] reaksiya bildirdi: { $a }, { $b }, { $c } və daha { $count } nəfər
   *[other] reaksiya bildirdi: { $a }, { $b }, { $c } və daha { $count } nəfər
}

react-details = Ətraflı baxmaq üçün sağ klik edin

jump-present = Ən son mesaja keç

jump-new = { $count ->
    [one] { $count } yeni mesaj
   *[other] { $count } yeni mesaj
}

jump-new-many = 99+ yeni mesaj

share-choose-chat = Hara yönləndirmək istədiyinizi seçin

self-destruct-share-failed = Özünü silmə taymeri dəyişdirilmədi

self-destruct-unshared = { $name } adlı istifadəçinin son mesajı öz-özünə silinməyəcək. Ola bilsin, onun tətbiqi hələ taymeri paylaşmır.
