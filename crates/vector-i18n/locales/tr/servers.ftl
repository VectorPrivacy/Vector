### tr: machine-drafted, awaiting review by native speakers.

server-notice-offline = Vector bu sunucuya son zamanlarda ulaşamadı. Sunucu yanıt verene kadar yüklemeler başka yere yönlendirilir.
server-notice-maxed = Bu sunucudaki bir kota doldu. Kota boşalana kadar yüklemeler başka yere yönlendirilir.
server-notice-no-access = Bu sunucu hesabından yükleme kabul etmiyor.
server-notice-disabled = Devre dışı — yüklemeler buraya yönlendirilmez.
server-remove = Kaldır
server-add-failed = Sunucu eklenemedi
server-disable = Devre dışı bırak
server-enable = Etkinleştir
server-latency = Gecikme
server-upload = Yükleme
server-best = En iyi
server-unit-ms = ms
server-unit-mbits = Mbit/sn
server-mbits = { $speed } Mbit/sn
server-uploads = { $count ->
    [one] { $count } yükleme
   *[other] { $count } yükleme
}
server-speed-of-last = { $count ->
    [one] Son yüklemenin hızı
   *[other] Son { $count } yüklemenin hızı
}
server-meter-of = / { $size }
server-accepts-up-to = { $size } boyutuna kadar dosya kabul eder.
server-no-access = Erişim yok
server-member = Üye
server-your-plan = Planın
server-per-file = dosya başına
server-storage = Depolama
server-files = { $count ->
    [one] { $count } dosya
   *[other] { $count } dosya
}
server-today = Bugün
server-resets = 00:00 UTC'de sıfırlanır
server-caps-title = Öğrendiklerimiz
server-caps-blurb = Bu sunucu neyi kabul ettiğini söylemiyor; bu yüzden Vector sen gönderdikçe öğrenir: her türden kabul ettiği en büyük dosya ve reddettiği türler. Yüklemeler otomatik olarak en uygun sunucuya yönlendirilir.
server-caps-loading = Yükleniyor…
server-caps-error = Yetenek verileri yüklenemedi.
server-caps-none = Henüz yetenek verisi yok. Vector, dosya gönderdikçe her sunucunun dosya türü ve boyut sınırlarını öğrenir.
server-caps-accepts = Kabul eder
server-caps-limited = Boyut sınırlı
server-caps-rejects = Reddeder
server-cap-encrypted = Şifreli
    .tip = Şifreli sohbet verisiyle denendi
server-cap-public = Herkese açık
    .tip = Herkese açık yüklemelerle denendi (avatar, afiş vb.)
server-cap-max = en çok { $size }
server-cap-rejects-from = ≥ { $size } reddeder

server-exists = Sunucu zaten var
server-not-found = Sunucu bulunamadı
server-is-default = Varsayılan sunucu özel sunucu olarak eklenemez
