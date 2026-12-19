### tr: machine-drafted, awaiting review by native speakers.

routing-standard = Standart
routing-in-use = Kullanımda
routing-choose = Vector'ın nasıl bağlanacağını seç.
routing-missing = Bu sürümde { $network } yok.
routing-direct-note = Rölelere ve sunuculara doğrudan bağlanır.
routing-connected = Bağlandı.
routing-bootstrapping-at = Başlatılıyor { $percent }%…
routing-bootstrapping = Başlatılıyor…
routing-failed = Başlatılamadı.
routing-starting = Başlıyor…
routing-connected-inside = Yalnızca I2P içinde bağlı.
routing-finding-router = Yönlendiricin aranıyor…
routing-building-tunnels = Tüneller kuruluyor…
routing-not-in-use = Kullanımda değil.
routing-held-call = Ağı değiştirmek için aramayı bitir.
routing-held-tor = Tor'un bağlanmayı bitirmesini bekle.
routing-retrying-in = { $seconds } sn sonra yeniden denenecek.
routing-retry-now = Şimdi dene
routing-retry = Yeniden dene
routing-choose-title = Ağ Seç
routing-tor-title = Trafiği Tor üzerinden yönlendir
routing-direct-title = Doğrudan Bağlantı
routing-route-through = Trafiği şuradan yönlendir: { $network }
routing-spoken-connected = { $network } bağlandı.
routing-spoken-failed = { $network } başlatılamadı.
routing-spoken-connecting = { $network } bağlanıyor.
routing-visit-tor = torproject.org'u aç
routing-use = Kullan: { $network }

## Tor

routing-tor-external = Çalışan Tor'u Kullan
routing-save = Kaydet
routing-find = Bul
routing-port = Bağlantı noktası
routing-found-tor-browser = Tor Browser { $port } numaralı bağlantı noktasında bulundu.
routing-found-tor = Tor { $port } numaralı bağlantı noktasında bulundu.
routing-no-tor = Tor bulunamadı. Tor Browser'ı aç veya tor'u başlat.
routing-bridges = Köprüleri Kullan
routing-multi-circuit = Çoklu Devre
routing-bridges-none = Yapılandırılmış köprü yok.
routing-bridges-count = { $count ->
    [one] { $count } köprü yapılandırıldı
   *[other] { $count } köprü yapılandırıldı
}
routing-obfs4-missing = obfs4 köprüleri için obfs4proxy kurulu olmalı. Kurulana kadar kaydetme başarısız olur.
routing-bridges-hint = Satır başına bir köprü. obfs4 önerilir (DPI'ı aşar). Özel köprüler için düz IP:bağlantı noktası parmak izi de çalışır.
routing-bridges-get = Köprüleri bridges.torproject.org adresinden al.
routing-apply-reconnect = Uygula ve Yeniden Bağlan
routing-circuit-new-tip = Yeni devre kur
routing-circuit-new = Yeni
routing-circuits = Devreler
routing-circuit-active = Etkin Devre
routing-circuits-external = Devreleri o Tor kurar. Yeni, her sunucuya yepyeni bir devre verir.
routing-circuits-active = { $count ->
    [one] etkin devre
   *[other] etkin devre
}
routing-circuits-across = { $hosts ->
    [one] { $hosts } ana makineye yayılmış. Her birinin devresi kendi bilgisinde.
   *[other] { $hosts } röle ve sunucuya yayılmış. Her birinin devresi kendi bilgisinde.
}
routing-circuit-building = Devre kuruluyor…
routing-circuit-failed = Başarısız: { $error }
routing-circuit-none = Etkin devre yok.
routing-hop-guard = Koruyucu
routing-hop-middle = Orta
routing-hop-exit = Çıkış
routing-hop-onion = Onion
routing-hop-rendezvous = Buluşma
routing-hop-bridge = { $position } · Köprü

## I2P

routing-connection = Bağlantı
routing-test = Sına
routing-router = Yönlendirici
routing-signs-in-as = Şu adla oturum açar: { $user }.
routing-remove = Kaldır
routing-sam-password = SAM Parolası
routing-username = Kullanıcı adı
routing-password = Parola
routing-add-sam-password = SAM Parolası Ekle
routing-address = Adres
routing-address-account = rölelerin
routing-address-shared = diğer sunucular
routing-new-address = Yeni Adres
routing-renew = Yenile
routing-i2p-only = Yalnızca I2P
routing-stranded = Rölelerinin hiçbiri I2P üzerinde değil.
routing-open-network = Açık Ağ
routing-only-note = Yalnızca I2P sunucuları ve eklediğin I2P adresleri.
routing-outproxies = Çıkış Vekilleri
routing-reset = Sıfırla
routing-move-up = Yukarı taşı
routing-move-down = Aşağı taşı
routing-stale = Son bilinen. I2P bağlı değil.
routing-on = Açık
routing-off = Kapalı
routing-name = Ad
routing-add-outproxy = Çıkış Vekili Ekle
routing-outproxies-max = En fazla { $count } çıkış vekili ekleyebilirsin.
routing-foot = SAM açık i2pd veya Java I2P ile çalışır.
routing-health-untried = Denenmedi
routing-health-resting = { $minutes } dk dinleniyor
routing-health-failing = Başarısız
routing-health-ok = Tamam
routing-health-ok-except = Tamam, bağlantı noktası hariç: { $ports }
routing-health-refuses = Bağlantı noktasını reddediyor: { $ports }
routing-health-unreached = Henüz ulaşılamadı

## The line over the chat list while the network holds traffic back. The pane is narrow, so
## these are short.

routing-notice-router-unreachable = I2P yönlendiricisi yanıt vermiyor.
routing-notice-sam-refused = Bu bağlantı noktası bir I2P yönlendiricisi değil.
routing-notice-sam-too-old = I2P yönlendiricisi Vector için çok eski.
routing-notice-sam-auth-required = I2P yönlendiricisi parola istiyor.
routing-notice-sam-auth-failed = I2P yönlendiricisi parolayı reddetti.
routing-notice-session-failed = I2P yönlendiricisi oturum açamadı.
routing-notice-session-lost = I2P'ye yeniden bağlanılıyor.
routing-notice-tor-failed = Tor bağlanamadı.
routing-notice-not-starting = { $network } başlamıyor.
routing-notice-unnamed-not-starting = Ağ başlamıyor.
routing-notice-stranded = Yalnızca I2P açık ve rölelerinin hiçbiri I2P üzerinde değil.
routing-notice-no-outproxy = Şu anda ulaşılabilir çıkış vekili yok.

## Routing's popups, toasts and notes

routing-new-address-toast = Yeni I2P adresi kullanımda.
routing-port-auto = Otomatik
routing-i2p-only-ask = Yalnızca I2P açılsın mı?
routing-i2p-only-ask-text = Rölelerinin hiçbiri I2P üzerinde değil. Yine de Yalnızca I2P açılsın mı?
routing-i2p-only-ask-confirm = Aç
routing-outproxy-remove-ask = { $name } kaldırılsın mı?
routing-outproxy-remove-text = Vector bu çıkış vekilini kullanmayı bırakır.
routing-outproxies-reset-ask = Yerleşik çıkış vekilleri kullanılsın mı?
routing-outproxies-reset-own = Kendi çıkış vekillerin kaldırılır.
routing-outproxies-reset-order = Yerleşik sıra geri gelir.
routing-address-copied = Adres kopyalandı
routing-no-router = { $port } numaralı bağlantı noktasında hiçbir I2P yönlendiricisi yanıt vermedi.
routing-switch-i2p-ask = I2P'ye geçilsin mi?
routing-switch-i2p-text = { $reason } Yine de geçilsin mi?
routing-switch = Geç
routing-keep-realtime-ask = Mini Uygulama oturumun korunsun mu?
routing-keep-realtime-text = { $network } dışında, doğrudan bağlanıyor.
routing-keep-realtime-end = Her şeyi { $network } üzerinde tutmak için bitir.
routing-keep = Koru
routing-end = Bitir
routing-bridges-add-apply = Köprü satırlarını ekle, sonra Uygula'ya bas.
routing-bridges-add-save = Köprü satırlarını ekle, sonra Kaydet'e bas.
routing-bridges-enabling = Köprüler etkinleştiriliyor, yeniden bağlanılıyor…
routing-bridges-disabling = Köprüler devre dışı bırakılıyor, yeniden bağlanılıyor…
routing-bridges-applying = Uygulanıyor ve yeniden bağlanılıyor…
routing-bridges-saving = Kaydediliyor…
routing-bridges-enabled = Köprüler etkin. Tor yeniden bağlandı.
routing-bridges-disabled = Köprüler devre dışı. Tor doğrudan yeniden bağlandı.
routing-bridges-on = Köprüler açık. Tor bunlar üzerinden bağlanacak.
routing-bridges-off = Köprüler kapalı. Tor doğrudan bağlanacak.
routing-bridges-saved = Köprüler kaydedildi. Tor bunları kullanacak.
routing-bridges-applied = Köprüler uygulandı. Tor yeniden bağlandı.
routing-port-range = 1 ile 65535 arasında bir bağlantı noktası gir.

## Why a network change was refused

routing-pref-not-loaded = Ağ tercihi yüklenmedi.
routing-change-before-login = Ağ burada yalnızca oturum açmadan önce değiştirilebilir.
routing-finish-signer = Önce imzalayıcı bağlantısını bitir veya iptal et.
routing-end-call = Ağı değiştirmek için aramayı bitir.
routing-save-failed = Ağ seçimi kaydedilemedi. Vector yeniden başlayana kadar geçerli olur.
routing-alias-needs-network = Bu adresi denetlemek için Tor veya I2P kullan.
routing-alias-own-relays = Vector bunları yalnızca senin kendi rölelerin için arar.
routing-tor-before-login = Tor burada yalnızca oturum açmadan önce değiştirilebilir.
routing-circuit-timeout = Devre kurulurken/okunurken zaman aşımı (20 sn)
