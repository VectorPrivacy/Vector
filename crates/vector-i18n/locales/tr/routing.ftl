### tr: machine-drafted, awaiting review by native speakers.

routing-standard = Standart
routing-in-use = Kullanımda
routing-choose = Vector'ın nasıl bağlanacağını seç.
routing-missing = Bu sürümde { $network } yok.
routing-direct-note = Rölelere ve sunuculara doğrudan bağlanır.
routing-connected = Bağlandı.
routing-bootstrapping-at = Başlatılıyor… %{ $percent }
routing-bootstrapping = Başlatılıyor…
routing-failed = Başlatılamadı.
routing-starting = Başlatılıyor…
routing-connected-inside = Yalnızca I2P içinde bağlı.
routing-finding-router = Yönlendiricin aranıyor…
routing-building-tunnels = Tüneller kuruluyor…
routing-not-in-use = Kullanımda değil.
routing-held-call = Ağı değiştirmek için aramayı bitir.
routing-held-tor = Tor'un bağlanmasını bekle.
routing-retrying-in = { $seconds } sn sonra tekrar denenecek.
routing-retry-now = Şimdi dene
routing-retry = Tekrar dene
routing-choose-title = Ağ seç
routing-tor-title = Trafiği Tor üzerinden geçir
routing-direct-title = Doğrudan bağlantı
routing-route-through = Trafiği { $network } üzerinden geçir
routing-spoken-connected = { $network } bağlandı.
routing-spoken-failed = { $network } başlatılamadı.
routing-spoken-connecting = { $network } bağlanıyor.
routing-visit-tor = torproject.org'u aç
routing-use = { $network } kullan

## Tor

routing-tor-external = Çalışan Tor'u kullan
routing-save = Kaydet
routing-find = Bul
routing-port = Port
routing-found-tor-browser = Tor Browser { $port } numaralı portta bulundu.
routing-found-tor = Tor { $port } numaralı portta bulundu.
routing-no-tor = Tor bulunamadı. Tor Browser'ı aç veya tor'u başlat.
routing-bridges = Köprüleri kullan
routing-multi-circuit = Çoklu devre
routing-bridges-none = Ayarlı köprü yok.
routing-bridges-count = { $count ->
    [one] { $count } köprü ayarlı
   *[other] { $count } köprü ayarlı
}
routing-obfs4-missing = obfs4 köprüleri için obfs4proxy yüklü olmalı. Yüklenene kadar kaydedilemez.
routing-bridges-hint = Her satıra bir köprü. obfs4 önerilir (derin paket incelemesini aşar). Özel köprülerde düz IP:port ve parmak izi de olur.
routing-bridges-get = Köprüleri bridges.torproject.org adresinden al.
routing-apply-reconnect = Uygula ve yeniden bağlan
routing-circuit-new-tip = Yeni devre kur
routing-circuit-new = Yeni
routing-circuits = Devreler
routing-circuit-active = Etkin devre
routing-circuits-external = Devreleri o Tor kuruyor. “Yeni” dersen her sunucu yeni bir devre alır.
routing-circuits-active = { $count ->
    [one] etkin devre
   *[other] etkin devre
}
routing-circuits-across = { $hosts ->
    [one] { $hosts } sunucuya dağılmış. Her birinin devresi kendi bilgilerinde.
   *[other] { $hosts } röle ve sunucuya dağılmış. Her birinin devresi kendi bilgilerinde.
}
routing-circuit-building = Devre kuruluyor…
routing-circuit-failed = Başarısız: { $error }
routing-circuit-none = Etkin devre yok.
routing-hop-guard = Giriş
routing-hop-middle = Orta
routing-hop-exit = Çıkış
routing-hop-onion = Onion
routing-hop-rendezvous = Buluşma
routing-hop-bridge = { $position } · Köprü

## I2P

routing-connection = Bağlantı
routing-test = Dene
routing-router = Yönlendirici
routing-signs-in-as = { $user } kullanıcısı olarak giriş yapar.
routing-remove = Kaldır
routing-sam-password = SAM parolası
routing-username = Kullanıcı adı
routing-password = Parola
routing-add-sam-password = SAM parolası ekle
routing-address = Adres
routing-address-account = rölelerin
routing-address-shared = diğer sunucular
routing-new-address = Yeni adres
routing-renew = Yenile
routing-i2p-only = Yalnızca I2P
routing-stranded = Rölelerinin hiçbiri I2P'de değil.
routing-open-network = Açık internet
routing-only-note = Yalnızca I2P sunucuları ve eklediğin I2P adresleri.
routing-outproxies = Çıkış proxy'leri
routing-reset = Sıfırla
routing-move-up = Yukarı taşı
routing-move-down = Aşağı taşı
routing-stale = Son bilinen adres. I2P bağlı değil.
routing-on = Açık
routing-off = Kapalı
routing-name = Ad
routing-add-outproxy = Çıkış proxy'si ekle
routing-outproxies-max = En fazla { $count } çıkış proxy'si ekleyebilirsin.
routing-foot = SAM açıkken i2pd veya Java I2P ile çalışır.
routing-health-untried = Denenmedi
routing-health-resting = { $minutes } dk dinleniyor
routing-health-failing = Çalışmıyor
routing-health-ok = Çalışıyor
routing-health-ok-except = Çalışıyor, şu portlar hariç: { $ports }
routing-health-refuses = Reddettiği portlar: { $ports }
routing-health-unreached = Henüz ulaşılamadı

## The line over the chat list while the network holds traffic back. The pane is narrow, so
## these are short.

routing-notice-router-unreachable = I2P yönlendiricisi yanıt vermiyor.
routing-notice-sam-refused = Bu port bir I2P yönlendiricisi değil.
routing-notice-sam-too-old = I2P yönlendiricisi Vector için çok eski.
routing-notice-sam-auth-required = I2P yönlendiricisi parola istiyor.
routing-notice-sam-auth-failed = I2P yönlendiricisi parolayı reddetti.
routing-notice-session-failed = I2P yönlendiricisi oturum açamadı.
routing-notice-session-lost = I2P'ye yeniden bağlanılıyor.
routing-notice-tor-failed = Tor bağlanamadı.
routing-notice-not-starting = { $network } başlamıyor.
routing-notice-unnamed-not-starting = Ağ başlamıyor.
routing-notice-stranded = “Yalnızca I2P” açık ve rölelerinin hiçbiri I2P'de değil.
routing-notice-no-outproxy = Şu anda hiçbir çıkış proxy'sine ulaşılamıyor.

## Routing's popups, toasts and notes

routing-new-address-toast = Yeni I2P adresin kullanımda.
routing-port-auto = Otomatik
routing-i2p-only-ask = “Yalnızca I2P” açılsın mı?
routing-i2p-only-ask-text = Rölelerinin hiçbiri I2P'de değil. “Yalnızca I2P” yine de açılsın mı?
routing-i2p-only-ask-confirm = Aç
routing-outproxy-remove-ask = { $name } kaldırılsın mı?
routing-outproxy-remove-text = Vector bu çıkış proxy'sini artık kullanmaz.
routing-outproxies-reset-ask = Hazır çıkış proxy'leri kullanılsın mı?
routing-outproxies-reset-own = Kendi eklediklerin kaldırılır.
routing-outproxies-reset-order = Hazır sıralama geri gelir.
routing-address-copied = Adres kopyalandı
routing-no-router = { $port } numaralı portta hiçbir I2P yönlendiricisi yanıt vermedi.
routing-switch-i2p-ask = I2P'ye geçilsin mi?
routing-switch-i2p-text = { $reason } Yine de geçilsin mi?
routing-switch = Geç
routing-keep-realtime-ask = Mini uygulama oturumun açık kalsın mı?
routing-keep-realtime-text = { $network } dışında, doğrudan bağlanıyor.
routing-keep-realtime-end = Her şey { $network } üzerinde kalsın istiyorsan oturumu bitir.
routing-keep = Açık kalsın
routing-end = Bitir
routing-bridges-add-apply = Köprü satırlarını ekle, sonra “Uygula” düğmesine bas.
routing-bridges-add-save = Köprü satırlarını ekle, sonra “Kaydet” düğmesine bas.
routing-bridges-enabling = Köprüler açılıyor, yeniden bağlanılıyor…
routing-bridges-disabling = Köprüler kapatılıyor, yeniden bağlanılıyor…
routing-bridges-applying = Uygulanıyor ve yeniden bağlanılıyor…
routing-bridges-saving = Kaydediliyor…
routing-bridges-enabled = Köprüler açık. Tor yeniden bağlandı.
routing-bridges-disabled = Köprüler kapalı. Tor doğrudan yeniden bağlandı.
routing-bridges-on = Köprüler açık. Tor onlar üzerinden bağlanacak.
routing-bridges-off = Köprüler kapalı. Tor doğrudan bağlanacak.
routing-bridges-saved = Köprüler kaydedildi. Tor onları kullanacak.
routing-bridges-applied = Köprüler uygulandı. Tor yeniden bağlandı.
routing-port-range = 1 ile 65535 arasında bir port gir.

## Why a network change was refused

routing-pref-not-loaded = Ağ tercihi yüklenmedi.
routing-change-before-login = Ağ, burada yalnızca giriş yapmadan önce değiştirilebilir.
routing-finish-signer = Önce imzalayıcı bağlantısını bitir veya iptal et.
routing-end-call = Ağı değiştirmek için aramayı bitir.
routing-save-failed = Ağ seçimin kaydedilemedi. Vector yeniden başlayana kadar geçerli olacak.
routing-alias-needs-network = Bu adresi denetlemek için Tor veya I2P kullan.
routing-alias-own-relays = Vector bunları yalnızca kendi rölelerin için arar.
routing-tor-before-login = Tor, burada yalnızca giriş yapmadan önce değiştirilebilir.
routing-circuit-timeout = Devre 20 saniye içinde kurulamadı veya okunamadı
