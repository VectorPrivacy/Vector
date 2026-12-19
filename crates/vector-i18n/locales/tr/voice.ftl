### tr: machine-drafted, awaiting review by native speakers.

voice-mute-for-me = Benim için sessize al
voice-unmute-for-me = Benim için sesi aç
voice-volume = Ses düzeyi

voice-server-mute = Sunucuda sessize al
voice-server-unmute = Sunucuda sesini aç
voice-server-deafen = Sunucuda sağırlaştır
voice-server-undeafen = Sunucuda sağırlaştırmayı kaldır
voice-move-to = { $channel } kanalına taşı
voice-disconnect = Bağlantıyı kes

voice-sharing-their-screen = Ekranını paylaşıyor
voice-camera-on = Kamera açık
voice-muted = Sessizde
voice-muted-by-mod = Moderatör tarafından sessize alındı
voice-deafened = Sağırlaştırıldı
voice-deafened-by-mod = Moderatör tarafından sağırlaştırıldı
voice-live = Canlı
voice-you = Sen
voice-stage-compact = Yalnızca yüzleri göster
voice-stage-minimise = Tek satıra daralt
voice-stage-expand = Tüm aramayı göster
voice-note-elsewhere = başka uygulama
voice-note-connecting = bağlanıyor
voice-elsewhere-tip = Bu aramada başka bir uygulamada: birbirinizi duyamazsınız
voice-path-direct = { $ms } ms, %{ NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) } kayıp, doğrudan
voice-path-relay = { $ms } ms, %{ NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) } kayıp, röle üzerinden
voice-path-usual-direct = { $ms } ms (genelde { $usual } ms), %{ NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) } kayıp, doğrudan
voice-path-usual-relay = { $ms } ms (genelde { $usual } ms), %{ NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) } kayıp, röle üzerinden
voice-link-loss = %{ $percent } kayıp
voice-hide-their-screen = Ekranını gizle
voice-show-their-screen = Ekranını göster

voice-mute-key = Sessize al ({ $key })
voice-unmute-key = Sesi aç ({ $key })
voice-deafen-key = Sağırlaştır ({ $key })
voice-undeafen-key = Sağırlaştırmayı kaldır ({ $key })
voice-camera-turn-off = Kamerayı kapat
voice-camera-turn-on = Kamerayı aç
voice-screen-stop = Ekran paylaşımını durdur
voice-screen-share = Ekranını paylaş
voice-leave = Aramadan ayrıl
voice-join = Sesliye katıl
voice-joining = Katılınıyor…

voice-your-screen = Ekranın
voice-their-screen = { $name } kişisinin ekranı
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
    [one] Ekranını paylaşıyorsun · { $count } izleyici
   *[other] Ekranını paylaşıyorsun · { $count } izleyici
}
voice-no-mic = Mikrofon erişimi yok: diğerleri seni duyamaz
voice-unstable = Bağlantın kararsız
voice-unstable-tip = Bağlantılarının çoğu yavaş veya paket kaybediyor
voice-no-audio = Sessiz
voice-waiting = Diğerleri bekleniyor · { $time }
voice-in-call-time = { $count ->
    [one] Aramada { $count } kişi · { $time }
   *[other] Aramada { $count } kişi · { $time }
}
voice-fallback-name = Sesli
voice-here-you = Burada bir sesli aramadasın
voice-here-someone = Biri sesli aramada
voice-restore = Kanala dön (Esc)
