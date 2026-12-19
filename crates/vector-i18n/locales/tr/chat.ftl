### tr: machine-drafted, awaiting review by native speakers.

day-today = Bugün
day-yesterday = Dün

typing-dm = Yazıyor...

typing-group = { $count ->
    [1] { $first } yazıyor...
    [2] { $first } ve { $second } yazıyor...
    [3] { $first }, { $second } ve { $third } yazıyor...
   *[other] Birkaç kişi yazıyor...
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> yazıyor
    [2] <b>{ $first }</b> ve <b>{ $second }</b> yazıyor
    [3] <b>{ $first }</b>, <b>{ $second }</b> ve <b>{ $third }</b> yazıyor
   *[other] Birkaç kişi yazıyor
}

hidden-blocked = Engellenen mesaj
hidden-unauthorized = Yetkisiz gönderen
hidden-no-send = Gönderemeyeceği yerde paylaşıldı
hidden-timed-out = Zaman aşımındayken gönderildi
hidden-blocked-run = { $count ->
    [one] { $count } engellenen mesaj
   *[other] { $count } engellenen mesaj
}
hidden-hide = { $what } · Gizle

system-left = <b>{ $name }</b> ayrıldı
system-joined = <b>{ $name }</b> katıldı
system-joined-via = <b>{ $name }</b> şu bağlantıyla katıldı: { $link }
system-removed = <b>{ $name }</b> çıkarıldı
system-wallpaper-changed = { $count ->
    [one] <b>{ $name }</b> duvar kâğıdını değiştirdi
   *[other] <b>{ $name }</b> duvar kâğıdını { $count } kez değiştirdi
}
system-wallpaper-removed = { $count ->
    [one] <b>{ $name }</b> duvar kâğıdını kaldırdı
   *[other] <b>{ $name }</b> duvar kâğıdını { $count } kez kaldırdı
}
system-pins-modified = { $count ->
    [one] <b>{ $name }</b> sabitlenenleri düzenledi
   *[other] <b>{ $name }</b> sabitlenenleri { $count } kez düzenledi
}
system-timer-set = <b>{ $name }</b> Kendini İmha Zamanlayıcısını şuna ayarladı: { $duration }
system-timer-off = <b>{ $name }</b> Kendini İmha Zamanlayıcısını kapattı
system-via-tip = Davet bağlantısı: { $name }

compose-lock-blocked = Mesaj göndermek için engeli kaldırın
compose-lock-dissolved = Bu topluluk dağıtıldı.
compose-lock-no-permission = Bu kanalda mesaj gönderemezsin
compose-lock-key-pending = Buraya yazmak için anahtarın yolda
compose-lock-timed-out = Şu zamana kadar zaman aşımındasın: { $until }

chat-end-blocked = Engellendi: bu kişiden yeni mesaj almayacaksın
chat-end-dissolved = Bu topluluk sahibi tarafından dağıtıldı.
chat-end-dissolved-named = { $name } sahibi tarafından dağıtıldı.

wallpaper-remove-title = Duvar kâğıdı kaldırılsın mı?
wallpaper-remove-text = Duvar kâğıdı kaldırılacak ve varsayılan temaya dönülecek. Bu değişiklik kişinizle ve diğer cihazlarınızla eşitlenir.
wallpaper-uploading = Yükleniyor…
wallpaper-uploading-percent = Yükleniyor… %{ $percent }

block-user-title = Kullanıcıyı Engelle
block-user-text = Bu kullanıcıyı engellemek istediğinden emin misin? Ondan artık doğrudan mesaj almayacaksın.

chat-notify-failed = Bildirim Ayarları
chat-mute-failed = Sessize Al

unread-jump-syncing = Eşitleniyor…
unread-jump-syncing-percent = Eşitleniyor… %{ $percent }
unread-jump-unreachable = İlk okunmamış mesaja ulaşılamadı.

emoji-unavailable-title = Emoji kullanılamıyor
emoji-unavailable-text = Bu emoji yüklenemedi (sunucu çevrimdışı olabilir veya dosya kaldırılmış olabilir).
emoji-unavailable-why = Bu emoji yüklenemedi ({ $why }).

block-user-done = Kullanıcı Engellendi
unblock-user-done = Kullanıcının Engeli Kaldırıldı
unblock-user-title = Engeli Kaldır
unblock-user-text = Engelini kaldıracağın kişi: { $name }. Emin misin?
request-accept-failed = Kabul edilemedi
wallpaper-remove-failed = Duvar kâğıdı kaldırılamadı
wallpaper-processing = Görsel işleniyor...
wallpaper-bad-image = Bu görsel kullanılamadı
wallpaper-edit-mode = Düzenleme Modu etkin.
wallpaper-static-title = Yalnızca sabit duvar kâğıtları
wallpaper-static-text = Vector duvar kâğıtları hareket etmez. Bunun yerine görselinin ilk karesini kullandık.
wallpaper-hidden-title = Arka Plan Duvar Kâğıdı
wallpaper-hidden-text = Duvar kâğıdın ayarlandı. Görmek istiyorsan <b>Ayarlar → Ekran → Arka Plan Duvar Kâğıdı</b> seçeneğini etkinleştir.
wallpaper-not-sent = Duvar kâğıdı gönderilemedi

chat-notes = Notlar
chat-notes-subtitle = Kendine Şifreli Notlar
chat-call = Ara
chat-options = Sohbet Seçenekleri
chat-menu-self-destruct = Kendini İmha Zamanlayıcısı
chat-menu-auto-translate = Otomatik Çeviri
chat-menu-edit-channel = Kanalı Düzenle
chat-menu-wallpaper-change = Duvar Kâğıdını Değiştir
chat-menu-wallpaper-remove = Duvar Kâğıdını Kaldır

self-destruct-permanent = Kalıcı
self-destruct-channel = Kanal Zamanlayıcısı ({ $duration })
self-destruct-years = { $count ->
    [one] { $count } Yıl
   *[other] { $count } Yıl
}
self-destruct-weeks = { $count ->
    [one] { $count } Hafta
   *[other] { $count } Hafta
}
self-destruct-days = { $count ->
    [one] { $count } Gün
   *[other] { $count } Gün
}
self-destruct-hours = { $count ->
    [one] { $count } Saat
   *[other] { $count } Saat
}
self-destruct-minutes = { $count ->
    [one] { $count } Dakika
   *[other] { $count } Dakika
}
self-destruct-seconds = { $count ->
    [one] { $count } Saniye
   *[other] { $count } Saniye
}

chat-timeline = Mesajlar
day-divider = <b>{ $day }</b>, { $time }
history-loading = Eski mesajlar yükleniyor…
history-failed = Eski mesajlar yüklenemedi
history-retry = Tekrar Dene
chat-unread-divider = Yeni
chat-start-channel-title = #{ $name } kanalına hoş geldin
chat-start-channel = Kanalın başlangıcı burası.
chat-start-channel-alone = Kanalın en başındasın, merhaba de! 👋
chat-start-limited = Geçmişinin başlangıcı burası.
chat-start-notes = Notlarının başlangıcı burası.
chat-start-dm = Sohbetinin başlangıcı burası.
unread-jump-lots = Çok sayıda okunmamış geçmiş var: yüklemeye devam edilsin mi?
unread-jump-count = { NUMBER($count) }+ yeni mesaj

request-title = Mesaj isteği
request-load-pictures = Medya ve profili yüklemek için kabul et
request-load = Medyayı yüklemek için kabul et
request-block = Engelle
request-accept = Kabul Et
emoji-why-cancelled = İptal edildi
emoji-why-not-found = Bulunamadı
emoji-why-invalid = Geçersiz görsel
emoji-why-too-large = Görsel çok büyük
emoji-why-no-cache = Önbellek klasörü yok
emoji-why-bad-url = Geçersiz emoji URL'si
emoji-why-integrity = Görsel bütünlük denetiminden geçemedi
wallpaper-blur = Bulanıklık
wallpaper-brightness = Parlaklık

react-by-1 = { $a } tepki verdi
react-by-2 = { $a } ve { $b } tepki verdi
react-by-3 = { $a }, { $b } ve { $c } tepki verdi
react-by-more = { $count ->
    [one] { $a }, { $b }, { $c } ve { $count } kişi daha tepki verdi
   *[other] { $a }, { $b }, { $c } ve { $count } kişi daha tepki verdi
}
react-details = Ayrıntılar için sağ tıkla

jump-present = Sona atla
jump-new = { $count ->
    [one] { $count } yeni mesaj
   *[other] { $count } yeni mesaj
}
jump-new-many = 99+ yeni mesaj
share-choose-chat = İletilecek bir sohbet seç
