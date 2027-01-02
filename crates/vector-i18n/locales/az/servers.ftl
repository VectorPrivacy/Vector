### az: machine-drafted, awaiting review by native speakers.

server-notice-offline = Vector bu serverə son vaxtlar qoşula bilməyib. O, yenidən cavab verənə qədər yükləmələr başqa serverlərə yönəldilir.

server-notice-maxed = Bu serverdəki limitlərdən biri dolub. Yer açılana qədər yükləmələr başqa serverlərə yönəldilir.

server-notice-no-access = Bu server hesabınızdan yükləmə qəbul etmir.

server-notice-disabled = Deaktivdir, yükləmələr bura yönəldilmir.

server-remove = Sil

server-add-failed = Serveri əlavə etmək mümkün olmadı

server-disable = Deaktiv et

server-enable = Aktiv et

server-latency = Gecikmə

server-upload = Yükləmə

server-best = Ən yaxşı

server-unit-ms = ms

server-unit-mbits = Mbit/san

server-mbits = { $speed } Mbit/san

server-uploads = { $count ->
    [one] { $count } yükləmə
   *[other] { $count } yükləmə
}

server-speed-of-last = { $count ->
    [one] Son yükləmənizin sürəti
   *[other] Son { $count } yükləmənizin sürəti
}

server-meter-of = / { $size }

server-accepts-up-to = { $size } ölçüsünə qədər fayl qəbul edir.

server-no-access = Giriş yoxdur

server-member = Üzv

server-your-plan = Tarifiniz

server-per-file = hər fayl üçün

server-storage = Yaddaş

server-files = { $count ->
    [one] { $count } fayl
   *[other] { $count } fayl
}

server-today = Bu gün

server-resets = 00:00 UTC-də sıfırlanır

server-caps-title = Öyrəndiklərimiz

server-caps-blurb = Bu server nə qəbul etdiyini bildirmir, ona görə Vector siz göndərdikcə öyrənir: hər növdən qəbul etdiyi ən böyük faylı və rədd etdiyi növləri. Yükləmələr avtomatik olaraq ən uyğun serverə yönəldilir.

server-caps-loading = Yüklənir…

server-caps-error = Serverin imkanlarını yükləmək mümkün olmadı.

server-caps-none = Hələ məlumat yoxdur. Siz fayl göndərdikcə Vector hər serverin fayl növü və ölçü limitlərini öyrənir.

server-caps-accepts = Qəbul edir

server-caps-limited = Ölçü limiti var

server-caps-rejects = Rədd edir

server-cap-encrypted = Şifrələnmiş
    .tip = Şifrələnmiş söhbət məlumatları ilə yoxlanıb

server-cap-public = Açıq
    .tip = Açıq yükləmələrlə yoxlanıb (profil şəkli, banner və s.)

server-cap-max = ən çoxu { $size }

server-cap-rejects-from = rədd edir: ≥ { $size }

server-exists = Bu server artıq var

server-not-found = Server tapılmadı

server-is-default = Standart serveri öz serveriniz kimi əlavə etmək olmur
