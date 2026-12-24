### tr: machine-drafted, awaiting review by native speakers.

moderation-title = Moderasyon
moderation-unnamed = Topluluk
moderation-epoch = Sürüm { $epoch }
moderation-close = Kapat
moderation-tab-members = Üyeler
moderation-tab-policies = Politikalar
moderation-search = Üye ara...

moderation-ago-unknown = bilinmiyor
moderation-ago-seconds = { $count } sn
moderation-ago-minutes = { $count } dk
moderation-ago-hours = { $count } sa
moderation-ago-days = { $count } g
moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) } y

moderation-raid = { $count ->
    [one] Baskın: { $count } hesap işaretlendi.
   *[other] Baskın: { $count } hesap işaretlendi.
}
moderation-raid-cohort = { $count } hesap aynı mesajı yazdı: “{ $sample }”.
moderation-raid-burst = { $count } hesap { $span } içinde katıldı.
moderation-raid-unticked = Bunların işaretini baştan kaldırdık, yani çıkarılacak olanlar bunlar.
moderation-publishing = Yayınlanıyor. Bitene kadar bu pencereyi kapatma.

moderation-stat-members = Üyeler
moderation-stat-trusted = Güvenilir
moderation-stat-staff = Yetkili
moderation-stat-flagged = İşaretli

moderation-filter-all = Herkes
moderation-filter-removing = Çıkarılacak
moderation-filter-staying = Kalacak
moderation-kept-note = Normalde herkes kalır. Birini çıkarmak için işaretini kaldır; anahtarlar yenilenince erişimini kaybeder.
moderation-no-match = Eşleşen üye yok.
moderation-protected = Korumalı
moderation-badge-owner = Kurucu
moderation-badge-you = Sen
moderation-badge-staff = Yetkili
moderation-badge-regular = Müdavim
moderation-badge-check = Bak
moderation-meta-here = <b>{ $age }</b> önce katıldı
moderation-meta-age-unknown = katılma tarihi bilinmiyor
moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> mesaj
   *[other] <b>{ $count }</b> mesaj
}
moderation-meta-distinct = <b>{ $count }</b> farklı
moderation-meta-via = davet: { $label }

moderation-staying = <b>{ $count }</b> kalacak
moderation-removing = <b>{ $count }</b> çıkarılacak
moderation-banlist = yasak listesi { $count }/{ $max }
moderation-revoke = { $count ->
    [one] { $count } daveti iptal et
   *[other] { $count } daveti iptal et
}
moderation-no-invites = Davet bağlantısı yok
moderation-remove-rotate = { $count } kişiyi çıkar ve anahtarları yenile
moderation-rotate = Anahtarları yenile
moderation-ban-rotate-count = { $count } kişiyi yasakla ve anahtarları yenile
moderation-ban-rotate = Yasakla ve anahtarları yenile
moderation-banlist-full = { $room ->
    [one] Yasak listesi en fazla { $max } kişi alır ve yalnızca { $room } yer kaldı. Bunun yerine anahtarları yenile, onda sınır yok.
   *[other] Yasak listesi en fazla { $max } kişi alır ve yalnızca { $room } yer kaldı. Bunun yerine anahtarları yenile, onda sınır yok.
}

moderation-revoke-title = Tüm davet bağlantılarını iptal et
moderation-revoke-text = { $count ->
    [one] Herkese açık davet bağlantısı iptal edilsin mi? Artık bu bağlantıyla kimse katılamaz. Mevcut üyeler etkilenmez.
   *[other] Herkese açık { $count } davet bağlantısının tümü iptal edilsin mi? Artık bu bağlantılarla kimse katılamaz. Mevcut üyeler etkilenmez.
}
moderation-remove-title = Üyeleri çıkar ve anahtarları yenile
moderation-remove-text = { $count ->
    [one] { $count } üye topluluktan çıkarılacak ve anahtarlar yalnızca kalan { $kept } kişi için yenilenecek. Üye listelerden silinir ve erişimini kaybeder ama yasaklanmaz.
   *[other] { $count } üye topluluktan çıkarılacak ve anahtarlar yalnızca kalan { $kept } kişi için yenilenecek. Üyeler listelerden silinir ve erişimlerini kaybeder ama yasaklanmaz.
}
moderation-remove-slow = Her üye için ayrı bir işlem yayınlanır, { $count } kişi biraz zaman alır.
moderation-rotate-title = Anahtarları yenile
moderation-rotate-text = Şu anda toplulukta olan herkes için anahtarları yeniler. Bir davet bağlantısı sızdıysa ama üyelerin hepsi gerçekse bunu kullan.
moderation-links-live = { $count ->
    [one] 1 davet bağlantısı hâlâ geçerli. Bağlantıyı bilen biri hemen geri gelebilir. Önce onu iptal et.
   *[other] { $count } davet bağlantısı hâlâ geçerli. Bağlantıları bilenler hemen geri gelebilir. Önce bunları iptal et.
}
moderation-ban-title = Yasakla ve anahtarları yenile
moderation-ban-text = { $count ->
    [one] { $count } üye yasaklanacak ve anahtarlar o üye olmadan yenilenecek. Üye yasak listesine eklenir, tüm rollerini kaybeder ve yasağı kalkana kadar yeniden katılamaz.
   *[other] { $count } üye yasaklanacak ve anahtarlar onlar olmadan yenilenecek. Üyeler yasak listesine eklenir, tüm rollerini kaybeder ve yasakları kalkana kadar yeniden katılamaz.
}

moderation-revoking = Davet bağlantıları iptal ediliyor…
moderation-revoked = { $count ->
    [one] { $count } davet bağlantısı iptal edildi
   *[other] { $count } davet bağlantısı iptal edildi
}
moderation-revoked-some = { $count } davet iptal edildi, { $failed } tanesi edilemedi
moderation-revoke-failed = İptal edilemedi
moderation-banning = { $count } kişi yasaklanıyor…
moderation-removing-progress = Çıkarılıyor: { $done }/{ $total }
moderation-removing-percent = %{ $percent } · Bitene kadar bu pencereyi kapatma.
moderation-rotating = Anahtarlar yenileniyor…
moderation-banned = { $count } kişi yasaklandı ve anahtarlar yenilendi.
moderation-removed = { $count } kişi çıkarıldı ve anahtarlar yenilendi.
moderation-removed-refused = { $count } kişi çıkarıldı ve anahtarlar yenilendi. { $refused } kişi çıkarılamadı.
moderation-rotated = Anahtarlar yenilendi.
moderation-ban-failed = Yasaklanamadı
moderation-ban-unrotated = Yasaklandı ama anahtarlar YENİLENMEDİ
moderation-ban-unrotated-text = { $count ->
    [one] { $count } hesap yasaklandı, artık mesaj gönderemez. Ama güncel anahtar hâlâ onda ve anahtarlar yenilenene kadar OKUYABİLİR. Tamamlamak için “Anahtarları yenile” seçeneğini kullan.
   *[other] { $count } hesap yasaklandı, artık mesaj gönderemezler. Ama güncel anahtar hâlâ onlarda ve anahtarlar yenilenene kadar OKUYABİLİRLER. Tamamlamak için “Anahtarları yenile” seçeneğini kullan.
}
moderation-remove-failed = Çıkarma işlemi tamamlanamadı
moderation-no-data = Moderasyon verisi yok.
