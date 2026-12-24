### tr: machine-drafted, awaiting review by native speakers.

server-notice-offline = Vector son zamanlarda bu sunucuya ulaşamadı. Yeniden yanıt verene kadar dosyaların başka sunuculara yüklenir.
server-notice-maxed = Bu sunucudaki kullanım hakkın doldu. Yenilenene kadar dosyaların başka sunuculara yüklenir.
server-notice-no-access = Bu sunucu hesabından dosya kabul etmiyor.
server-notice-disabled = Kapalı, buraya dosya yüklenmez.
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
server-accepts-up-to = En fazla { $size } boyutunda dosya kabul eder.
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
server-resets = 00:00 UTC'de yenilenir
server-caps-title = Şimdiye kadar öğrendiklerimiz
server-caps-blurb = Bu sunucu neleri kabul ettiğini söylemiyor. Vector sen dosya gönderdikçe öğreniyor: her türden kabul ettiği en büyük dosya ve reddettiği türler. Dosyaların otomatik olarak en uygun sunucuya yüklenir.
server-caps-loading = Yükleniyor…
server-caps-error = Sunucu bilgileri yüklenemedi.
server-caps-none = Henüz bilgi yok. Vector, sen dosya gönderdikçe her sunucunun dosya türü ve boyut sınırlarını öğrenir.
server-caps-accepts = Kabul ediyor
server-caps-limited = Boyut sınırı var
server-caps-rejects = Reddediyor
server-cap-encrypted = Şifreli
    .tip = Şifreli sohbet verisiyle denendi
server-cap-public = Herkese açık
    .tip = Herkese açık yüklemelerle denendi (profil resmi, afiş vb.)
server-cap-max = en fazla { $size }
server-cap-rejects-from = { $size } ve üzerini reddediyor

server-exists = Bu sunucu zaten ekli
server-not-found = Sunucu bulunamadı
server-is-default = Varsayılan bir sunucu özel sunucu olarak eklenemez
