### tr: machine-drafted, awaiting review by native speakers.

moderation-title = Moderasyon
moderation-unnamed = Topluluk
moderation-epoch = Dönem { $epoch }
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
moderation-raid-cohort = { $count } hesap “{ $sample }” yazdı.
moderation-raid-burst = { $count } hesap birbirinden { $span } arayla katıldı.
moderation-raid-unticked = İşaretsiz başlarlar; yani çıkarılacak olanlar bunlardır.
moderation-publishing = Yayınlanıyor. Bitene kadar bunu açık tut.

moderation-stat-members = Üyeler
moderation-stat-trusted = Güvenilir
moderation-stat-staff = Yetkili
moderation-stat-flagged = İşaretli

moderation-filter-all = Herkes
moderation-filter-removing = Çıkarılacak
moderation-filter-staying = Kalacak
moderation-kept-note = Varsayılan olarak herkes kalır. Bir sonraki döndürmede birini uzaklaştırmak için işaretini kaldır.
moderation-no-match = Eşleşen üye yok.
moderation-protected = Korumalı
moderation-badge-owner = Sahip
moderation-badge-you = Sen
moderation-badge-staff = Yetkili
moderation-badge-regular = Düzenli
moderation-badge-check = İncele
moderation-meta-here = <b>{ $age }</b> önce katıldı
moderation-meta-age-unknown = süre bilinmiyor
moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> mesaj
   *[other] <b>{ $count }</b> mesaj
}
moderation-meta-distinct = <b>{ $count }</b> farklı
moderation-meta-via = { $label } üzerinden

moderation-staying = <b>{ $count }</b> kalıyor
moderation-removing = <b>{ $count }</b> çıkarılıyor
moderation-banlist = yasak listesi { $count }/{ $max }
moderation-revoke = { $count ->
    [one] { $count } daveti iptal et
   *[other] { $count } daveti iptal et
}
moderation-no-invites = Davet bağlantısı yok
moderation-remove-rotate = { $count } kişiyi çıkar ve döndür
moderation-rotate = Anahtarları döndür
moderation-ban-rotate-count = { $count } kişiyi yasakla ve döndür
moderation-ban-rotate = Yasakla ve döndür
moderation-banlist-full = { $room ->
    [one] Yasak listesi { $max } kişi alır; yalnızca { $room } yer boş. Bunun yerine anahtarları döndür: sınırı yok.
   *[other] Yasak listesi { $max } kişi alır; yalnızca { $room } yer boş. Bunun yerine anahtarları döndür: sınırı yok.
}

moderation-revoke-title = Tüm davet bağlantılarını iptal et
moderation-revoke-text = { $count ->
    [one] Herkese açık davet bağlantısı kaldırılsın mı? Bağlantıya sahip olanlar artık katılamaz. Mevcut üyeler etkilenmez.
   *[other] Herkese açık { $count } davet bağlantısının tümü kaldırılsın mı? Bağlantılara sahip olanlar artık katılamaz. Mevcut üyeler etkilenmez.
}
moderation-remove-title = Üyeleri çıkar ve döndür
moderation-remove-text = { $count ->
    [one] { $count } üye topluluktan çıkarılacak, ardından yalnızca kalan { $kept } kişinin izleyebileceği yeni bir dönem oluşturulacak. Üye, herkesin üye listesinden silinir ve erişimini kaybeder; yasaklanmaz.
   *[other] { $count } üye topluluktan çıkarılacak, ardından yalnızca kalan { $kept } kişinin izleyebileceği yeni bir dönem oluşturulacak. Üyeler, herkesin üye listesinden silinir ve erişimlerini kaybeder; yasaklanmazlar.
}
moderation-remove-slow = Bu işlem her üye için ayrı bir çıkarma yayınlar; { $count } kişi için biraz zaman alır.
moderation-rotate-title = Anahtarları döndür
moderation-rotate-text = Şu anda toplulukta olan herkes için yeni bir dönem oluştur. Bir davet bağlantısı sızdığında ama üyelerin hepsi gerçekse bunu kullan.
moderation-links-live = { $count ->
    [one] 1 davet bağlantısı hâlâ geçerli. Bağlantıya sahip olan, bundan hemen sonra yeniden katılabilir. Önce onu iptal et.
   *[other] { $count } davet bağlantısı hâlâ geçerli. Bağlantılara sahip olanlar, bundan hemen sonra yeniden katılabilir. Önce bunları iptal et.
}
moderation-ban-title = Yasakla ve döndür
moderation-ban-text = { $count ->
    [one] { $count } üye yasaklanacak ve anahtarlar onun dışında döndürülecek. Üye yasak listesine eklenir, tüm rollerini kaybeder ve yasağı kalkana kadar yeniden katılamaz.
   *[other] { $count } üye yasaklanacak ve anahtarlar onların dışında döndürülecek. Üyeler yasak listesine eklenir, tüm rollerini kaybeder ve yasakları kalkana kadar yeniden katılamaz.
}

moderation-revoking = Davet bağlantıları iptal ediliyor…
moderation-revoked = { $count ->
    [one] { $count } davet bağlantısı iptal edildi
   *[other] { $count } davet bağlantısı iptal edildi
}
moderation-revoked-some = { $count } iptal edildi, { $failed } başarısız
moderation-revoke-failed = İptal edilemedi
moderation-banning = { $count } kişi yasaklanıyor…
moderation-removing-progress = Çıkarılıyor { $done }/{ $total }
moderation-removing-percent = %{ $percent } — bitene kadar bunu açık tut.
moderation-rotating = Anahtarlar döndürülüyor…
moderation-banned = { $count } kişi yasaklandı ve anahtarlar döndürüldü.
moderation-removed = { $count } kişi çıkarıldı ve anahtarlar döndürüldü.
moderation-removed-refused = { $count } kişi çıkarıldı ve anahtarlar döndürüldü. { $refused } kişi reddetti.
moderation-rotated = Anahtarlar döndürüldü.
moderation-ban-failed = Yasaklanamadı
moderation-ban-unrotated = Yasaklandı ama anahtarlar DÖNDÜRÜLMEDİ
moderation-ban-unrotated-text = { $count ->
    [one] { $count } hesap yasaklandı ve mesaj gönderemez. Ancak güncel anahtar hâlâ onda ve döndürme tamamlanana kadar OKUYABİLİR. Bitirmek için "Anahtarları döndür" seçeneğini kullan.
   *[other] { $count } hesap yasaklandı ve mesaj gönderemez. Ancak güncel anahtar hâlâ onlarda ve döndürme tamamlanana kadar OKUYABİLİRLER. Bitirmek için "Anahtarları döndür" seçeneğini kullan.
}
moderation-remove-failed = Çıkarma tamamlanamadı
moderation-no-data = Moderasyon verisi yok.
