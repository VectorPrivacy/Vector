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
   *[other] { $count } kişi yazıyor
}
doing-recording = <b>{ $name }</b> sesli mesaj kaydediyor
doing-recording-short = <b>{ $name }</b> ses kaydediyor
doing-sending-file = <b>{ $name }</b> dosya gönderiyor
doing-sending-image = <b>{ $name }</b> görsel gönderiyor
doing-sending-video = <b>{ $name }</b> video gönderiyor
doing-sending-audio = <b>{ $name }</b> ses dosyası gönderiyor
doing-sending-voice = <b>{ $name }</b> sesli mesaj gönderiyor
doing-and-others = { $said }, { $count ->
    [one] { $count } kişi daha yazıyor
   *[other] { $count } kişi daha yazıyor
}
doing-as-yapping = <b>{ $name }</b> çene çalıyor
doing-as-scribing = <b>{ $name }</b> kaleme alıyor
doing-as-pondering = <b>{ $name }</b> derin düşünüyor
doing-as-waffling = <b>{ $name }</b> lafı uzatıyor
doing-as-spilling-tea = <b>{ $name }</b> dedikodu yapıyor
doing-as-ranting = <b>{ $name }</b> söyleniyor
doing-as-cooking = <b>{ $name }</b> bir şeyler pişiriyor
doing-as-scheming = <b>{ $name }</b> plan kuruyor
doing-as-strongly-debating = <b>{ $name }</b> ateşli tartışıyor
doing-as-daydreaming = <b>{ $name }</b> hayal kuruyor
doing-as-overthinking = <b>{ $name }</b> kafaya takıyor
doing-as-typing-with-paws = <b>{ $name }</b> patiyle yazıyor
doing-words-typing = yazıyor
doing-words-yapping = çene çalıyor
doing-words-scribing = kaleme alıyor
doing-words-pondering = derin düşünüyor
doing-words-waffling = lafı uzatıyor
doing-words-spilling-tea = dedikodu yapıyor
doing-words-ranting = söyleniyor
doing-words-cooking = bir şeyler pişiriyor
doing-words-scheming = plan kuruyor
doing-words-strongly-debating = ateşli tartışıyor
doing-words-daydreaming = hayal kuruyor
doing-words-overthinking = kafaya takıyor
doing-words-typing-with-paws = patiyle yazıyor
doing-own-hint = intikam planlıyor
doing-preview-recording = Sesli mesaj kaydediliyor...
doing-preview-file = Dosya gönderiliyor...
doing-preview-image = Görsel gönderiliyor...
doing-preview-video = Video gönderiliyor...
doing-preview-audio = Ses dosyası gönderiliyor...
doing-preview-voice = Sesli mesaj gönderiliyor...

hidden-blocked = Engellenen mesaj
hidden-unauthorized = Bu kanala yazma izni yok
hidden-no-send = Yazamadığı bir kanala gönderildi
hidden-timed-out = Geçici olarak susturulmuşken gönderildi
hidden-blocked-run = { $count ->
    [one] { $count } mesaj engellendi
   *[other] { $count } mesaj engellendi
}
hidden-hide = { $what } · Gizle

system-left = <b>{ $name }</b> ayrıldı
system-joined = <b>{ $name }</b> katıldı
system-joined-via = <b>{ $name }</b> bir davetle katıldı: { $link }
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
system-hide-title = { $count ->
    [one] Bu sistem mesajı gizlensin mi?
   *[other] Bu { $count } sistem mesajı gizlensin mi?
}
system-hide-text = { $count ->
    [one] Bu sistem mesajı topluluktaki herkes için kalıcı olarak gizlenir. Bu geri alınamaz.
   *[other] Bu sistem mesajları topluluktaki herkes için kalıcı olarak gizlenir. Bu geri alınamaz.
}
system-timer-set = <b>{ $name }</b> kendini imha zamanlayıcısını ayarladı: { $duration }
system-timer-off = <b>{ $name }</b> kendini imha zamanlayıcısını kapattı
system-via-tip = Davet bağlantısı: { $name }

compose-lock-blocked = Mesaj göndermek için engeli kaldır
compose-lock-dissolved = Bu topluluk kapatıldı.
compose-lock-no-permission = Bu kanalda mesaj gönderemezsin
compose-lock-key-pending = Buraya yazmanı sağlayacak anahtar yolda
compose-lock-timed-out = Geçici olarak susturuldun (bitiş: { $until })

chat-end-blocked = Engellendi: Bu kişiden artık mesaj almayacaksın
chat-end-dissolved = Kurucusu bu topluluğu kapattı.
chat-end-dissolved-named = { $name } topluluğu kurucusu tarafından kapatıldı.

wallpaper-remove-title = Duvar kâğıdı kaldırılsın mı?
wallpaper-remove-text = Duvar kâğıdı kaldırılacak ve varsayılan temaya dönülecek. Değişiklik sohbet ettiğin kişide ve diğer cihazlarında da görünecek.
wallpaper-uploading = Yükleniyor…
wallpaper-uploading-percent = Yükleniyor… %{ $percent }

block-user-title = Kullanıcıyı engelle
block-user-text = Bu kullanıcıyı engellemek istediğinden emin misin? Artık ondan doğrudan mesaj almayacaksın.

chat-notify-failed = Bildirim ayarları
chat-mute-failed = Sessize al

unread-jump-syncing = Eşitleniyor…
unread-jump-syncing-percent = Eşitleniyor… %{ $percent }
unread-jump-unreachable = İlk okunmamış mesaja ulaşılamadı.

emoji-unavailable-title = Emoji kullanılamıyor
emoji-unavailable-text = Bu emoji yüklenemedi (sunucu çevrimdışı olabilir veya dosya kaldırılmış olabilir).
emoji-unavailable-why = Bu emoji yüklenemedi ({ $why }).

block-user-done = Kullanıcı engellendi
unblock-user-done = Engel kaldırıldı
unblock-user-title = Engeli kaldır
unblock-user-text = { $name } adlı kişinin engeli kaldırılsın mı?
request-accept-failed = Kabul edilemedi
wallpaper-remove-failed = Duvar kâğıdı kaldırılamadı
self-destruct-share-failed = Kendini imha zamanlayıcısı değiştirilmedi
self-destruct-unshared = Gelen en yeni mesajda kendini imha ayarı yok ({ $name }). Kullandığı uygulama zamanlayıcıyı henüz paylaşmıyor olabilir.
wallpaper-processing = Görsel işleniyor...
wallpaper-bad-image = Bu görsel kullanılamadı
wallpaper-edit-mode = Düzenleme modu açık.
wallpaper-static-title = Yalnızca hareketsiz duvar kâğıtları
wallpaper-static-text = Vector'da duvar kâğıtları hareket etmez. Görselinin ilk karesini kullandık.
wallpaper-hidden-title = Arka plan duvar kâğıdı
wallpaper-hidden-text = Duvar kâğıdın ayarlandı. Görmek istiyorsan <b>Ayarlar → Ekran → Arka plan duvar kâğıdı</b> seçeneğini etkinleştir.
wallpaper-not-sent = Duvar kâğıdı gönderilemedi

chat-notes = Notlar
chat-notes-subtitle = Kendine şifreli notlar
chat-call = Ara
chat-options = Sohbet seçenekleri
chat-menu-self-destruct = Kendini imha zamanlayıcısı
chat-menu-auto-translate = Otomatik çeviri
chat-menu-edit-channel = Kanalı düzenle
chat-menu-wallpaper-change = Duvar kâğıdını değiştir
chat-menu-wallpaper-remove = Duvar kâğıdını kaldır

self-destruct-permanent = Kalıcı
self-destruct-channel = Kanal zamanlayıcısı ({ $duration })
self-destruct-years = { $count ->
    [one] { $count } yıl
   *[other] { $count } yıl
}
self-destruct-weeks = { $count ->
    [one] { $count } hafta
   *[other] { $count } hafta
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
    [one] { $count } dakika
   *[other] { $count } dakika
}
self-destruct-seconds = { $count ->
    [one] { $count } saniye
   *[other] { $count } saniye
}

chat-timeline = Mesajlar
day-divider = <b>{ $day }</b>, { $time }
history-loading = Eski mesajlar yükleniyor…
history-failed = Eski mesajlar yüklenemedi
history-retry = Tekrar dene
chat-unread-divider = Yeni
chat-start-channel-title = #{ $name } kanalına hoş geldin
chat-start-channel = Kanal burada başlıyor.
chat-start-channel-alone = Kanal burada başlıyor. Hadi, bir merhaba de! 👋
chat-start-limited = Geçmişin burada başlıyor.
chat-start-notes = Notların burada başlıyor.
chat-start-dm = Sohbetiniz burada başlıyor.
unread-jump-lots = Çok fazla okunmamış mesaj var. Yüklemeye devam edilsin mi?
unread-jump-count = {NUMBER($count)}+ yeni mesaj

request-title = Mesaj isteği
request-load-pictures = Medya ve profili yüklemek için kabul et
request-load = Medyayı yüklemek için kabul et
request-block = Engelle
request-accept = Kabul et
emoji-why-cancelled = İptal edildi
emoji-why-not-found = Bulunamadı
emoji-why-invalid = Geçersiz görsel
emoji-why-too-large = Görsel çok büyük
emoji-why-no-cache = Önbellek klasörü yok
emoji-why-bad-url = Geçersiz emoji adresi
emoji-why-integrity = Görsel bütünlük denetimini geçemedi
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

jump-present = En son mesaja git
jump-new = { $count ->
    [one] { $count } yeni mesaj
   *[other] { $count } yeni mesaj
}
jump-new-many = 99+ yeni mesaj
share-choose-chat = İletilecek bir sohbet seç
