### tr: machine-drafted, awaiting review by native speakers.

## Sensitivity

policies-relaxed = Esnek
    .desc = Uyarmak için tek mesajda iki eşleşme gerekir, güven puanı düşüktür.
policies-balanced = Dengeli
    .desc = Tek eşleşme yeter, şablonun kendi güven puanı kullanılır.
policies-strict = Sıkı
    .desc = Tek eşleşme yeter, güven puanı yüksektir.
policies-sensitivity = Hassasiyet
policies-sensitivity-intro = Hassasiyet, bir kuralın devreye girmesi için ne kadar gerektiğini ve sonucun ne kadar kesin sayılacağını belirler.
policies-sensitivity-relaxed = Esnek: Tek mesajda iki eşleşme, düşük güven puanı.
policies-sensitivity-balanced = Dengeli: Tek eşleşme, şablonun kendi güven puanı.
policies-sensitivity-strict = Sıkı: Tek eşleşme, yüksek güven puanı.

## Why a policy can't be previewed yet

policies-not-ready = Bu politika henüz hazır değil.
policies-no-rules = Önizlemeden önce en az bir kural ekle.
policies-no-domains = Kurallarından birinde hiç alan adı yok.
policies-no-words = Kurallarından birinde hiç sözcük yok.
policies-invalid = Bu politika geçerli değil.
policies-save-failed = Politika kaydedilemedi

## The policy list

policies-builtin = Vector varsayılanları
policies-builtin-running = Baskınlara karşı izleniyor · çalışıyor
policies-builtin-replaced = Aşağıdaki kendi sürümün bunun yerini aldı.
policies-inspect = Kuralları gör
policies-active = { $count ->
    [one] { $count } kural · etkin
   *[other] { $count } kural · etkin
}
policies-paused = { $count ->
    [one] { $count } kural · duraklatıldı
   *[other] { $count } kural · duraklatıldı
}
policies-not-running = Çalışmıyor: { $reason }
policies-not-running-invalid = Çalışmıyor: geçersiz

## Templates and the editor

policies-templates = Hazır şablonla başla
policies-catches = Yakaladığı örnek: { $example }
policies-after-another = yalnızca başka bir kural devreye girdikten sonra
policies-no-channels = Bu toplulukta kanal yok.
policies-loading-channels = Kanallar yükleniyor…
policies-words-placeholder = her satıra bir sözcük
policies-spoiler-placeholder = Spoiler filtresi

## The preview

policies-preview-failed = Hazır değil: { $reason }
policies-preview-head = Bu politika son 7 günde { $count ->
    [one] <b>{ $count }</b> üyeyi
   *[other] <b>{ $count }</b> üyeyi
} işaretler ve { $cited ->
    [one] <b>{ $cited }</b> mesajı
   *[other] <b>{ $cited }</b> mesajı
} örnek gösterirdi.
policies-preview-nothing = { $count ->
    [one] { $count } mesaj denetlendi, hiçbiri bu kurala takılmadı. Genelde iyi haberdir ama kuralın işe yarayıp yaramadığını da göstermez. Birinin yazdığını bildiğin bir sözcükle dene.
   *[other] { $count } mesaj denetlendi, hiçbiri bu kurala takılmadı. Genelde iyi haberdir ama kuralın işe yarayıp yaramadığını da göstermez. Birinin yazdığını bildiğin bir sözcükle dene.
}
policies-shielded-name = { $count ->
    [one] { $name } ({ $count } mesaj)
   *[other] { $name } ({ $count } mesaj)
}
policies-shielded = { $count ->
    [one] { $count } güvenilir üye de bu kurala takıldı, yalnızca güvenilir olduğu için işaretlenmedi: { $names }. Bu kuralı baskıncılar için yazdıysan, sıradan konuşmaları da yakalıyor.
   *[other] { $count } güvenilir üye de bu kurala takıldı, yalnızca güvenilir oldukları için işaretlenmediler: { $names }. Bu kuralı baskıncılar için yazdıysan, sıradan konuşmaları da yakalıyor.
}
policies-unchecked = Burada denetlenmeyenler: { $rules }
policies-suspected = { $score } · şüpheli
policies-provable = { $score } · kesin
policies-checking = Gerçek mesajlar denetleniyor…
policies-preview = Gerçek mesajlarda önizle
policies-enable = Bu politikayı etkinleştir
policies-preview-first = Açmadan önce önizle
