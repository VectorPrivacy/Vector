### tr: machine-drafted, awaiting review by native speakers.

voice-mute-for-me = Benim için sessize al
voice-unmute-for-me = Benim için sesi aç
voice-volume = Ses düzeyi

voice-server-mute = Herkes için mikrofonunu kapat
voice-server-unmute = Herkes için mikrofonunu aç
voice-server-deafen = Herkes için sağırlaştır
voice-server-undeafen = Herkes için sağırlaştırmayı kaldır
voice-move-to = { $channel } kanalına taşı
voice-disconnect = Bağlantıyı kes

voice-sharing-their-screen = Ekranını paylaşıyor
voice-camera-on = Kamera açık
voice-muted = Mikrofon kapalı
voice-muted-by-mod = Mikrofonunu bir moderatör kapattı
voice-deafened = Sağırlaştırıldı
voice-deafened-by-mod = Bir moderatör sağırlaştırdı
voice-live = Canlı
voice-you = Sen
voice-stage-compact = Yalnızca yüzleri göster
voice-stage-minimise = Tek satıra sığdır
voice-stage-expand = Tüm aramayı göster
voice-note-elsewhere = başka bir uygulama
voice-note-connecting = bağlanıyor
voice-elsewhere-tip = Aramaya başka bir uygulamadan katılmış: Birbirinizi duyamazsınız
voice-path-direct = { $ms } ms, %{ NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) } kayıp, doğrudan bağlantı
voice-path-relay = { $ms } ms, %{ NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) } kayıp, röle üzerinden
voice-path-usual-direct = { $ms } ms (genelde { $usual } ms), %{ NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) } kayıp, doğrudan bağlantı
voice-path-usual-relay = { $ms } ms (genelde { $usual } ms), %{ NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) } kayıp, röle üzerinden
voice-link-loss = %{ $percent } kayıp
voice-hide-their-screen = Ekranını gizle
voice-show-their-screen = Ekranını göster

voice-mute-key = Mikrofonu kapat ({ $key })
voice-unmute-key = Mikrofonu aç ({ $key })
voice-deafen-key = Sağırlaştır ({ $key })
voice-undeafen-key = Sağırlaştırmayı kaldır ({ $key })
voice-camera-turn-off = Kameranı kapat
voice-camera-turn-on = Kameranı aç
voice-screen-stop = Ekranını paylaşmayı durdur
voice-screen-share = Ekranını paylaş
voice-leave = Aramadan ayrıl
voice-join = Sese katıl
voice-joining = Katılınıyor…

voice-your-screen = Ekranın
voice-their-screen = Ekranı paylaşan: { $name }
voice-smaller = Küçült
voice-bigger = Büyüt
voice-hide = Gizle

voice-nobody = Henüz kimse yok
voice-in-call = { $count ->
    [one] Aramada { $count } kişi
   *[other] Aramada { $count } kişi
}
voice-sharing = Ekranını paylaşıyorsun
voice-sharing-watched = { $count ->
    [one] Ekranını paylaşıyorsun · { $count } kişi izliyor
   *[other] Ekranını paylaşıyorsun · { $count } kişi izliyor
}
voice-no-mic = Mikrofon izni yok: Diğerleri seni duyamaz
voice-unstable = Bağlantın kararsız
voice-unstable-tip = Bağlantılarının çoğu yavaş veya veri kaybediyor
voice-no-audio = Ses yok
voice-waiting = Diğerleri bekleniyor · { $time }
voice-in-call-time = { $count ->
    [one] Aramada { $count } kişi · { $time }
   *[other] Aramada { $count } kişi · { $time }
}
voice-fallback-name = Sesli
voice-here-you = Buradaki sesli aramadasın
voice-here-someone = Sesli aramada biri var
voice-restore = Kanala dön (Esc)
