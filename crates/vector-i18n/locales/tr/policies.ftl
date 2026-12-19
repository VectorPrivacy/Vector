### tr: machine-drafted, awaiting review by native speakers.

## Sensitivity

policies-relaxed = Esnek
    .desc = Bir şey söylemeden önce tek mesajda iki eşleşme gerekir, daha düşük güvenle.
policies-balanced = Dengeli
    .desc = Bir eşleşme yeter, şablonun kendi güven düzeyinde.
policies-strict = Sıkı
    .desc = Bir eşleşme yeter, daha yüksek güvenle.
policies-sensitivity = Hassasiyet
policies-sensitivity-intro = Hassasiyet, bir kuralı tetiklemek için ne kadarının gerektiğini ve sonucun ne kadar güvenilir olduğunu belirler.
policies-sensitivity-relaxed = Esnek: tek mesajda iki eşleşme, daha düşük güvenle.
policies-sensitivity-balanced = Dengeli: bir eşleşme, şablonun kendi güven düzeyinde.
policies-sensitivity-strict = Sıkı: bir eşleşme, daha yüksek güvenle.

## Why a policy can't be previewed yet

policies-not-ready = Bu politika henüz hazır değil.
policies-no-rules = Önizlemeden önce en az bir kural ekle.
policies-no-domains = Kurallarından birinde hiç alan adı yok.
policies-no-words = Kurallarından birinde hiç sözcük yok.
policies-invalid = Bu politika geçerli değil.
policies-save-failed = Politika kaydedilemedi

## The policy list

policies-builtin = Vector varsayılanları
policies-builtin-running = Baskın dalgaları izleniyor · çalışıyor
policies-builtin-replaced = Aşağıdaki kendi sürümünle değiştirildi.
policies-inspect = Kurallara bak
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

policies-templates = Bir şablonla başla
policies-catches = Yakalar: { $example }
policies-after-another = yalnızca başka bir kural tetiklendikten sonra
policies-no-channels = Bu toplulukta kanal yok.
policies-loading-channels = Kanallar yükleniyor…
policies-words-placeholder = satır başına bir sözcük
policies-spoiler-placeholder = Spoiler filtresi

## The preview

policies-preview-failed = Hazır değil: { $reason }
policies-preview-head = Son 7 günde bu politika { $count ->
    [one] <b>{ $count }</b> üyeyi
   *[other] <b>{ $count }</b> üyeyi
} işaretler ve { $cited ->
    [one] <b>{ $cited }</b> mesajı
   *[other] <b>{ $cited }</b> mesajı
} gösterirdi.
policies-preview-nothing = { $count ->
    [one] { $count } mesaja karşı denetlendi ve hiçbir şey bu kuralı tetiklemedi. Genellikle iyi haber, ama önizleme kuralın işe yarayıp yaramadığını söyleyemez. Birinin kullandığını bildiğin bir sözcüğü dene.
   *[other] { $count } mesaja karşı denetlendi ve hiçbir şey bu kuralı tetiklemedi. Genellikle iyi haber, ama önizleme kuralın işe yarayıp yaramadığını söyleyemez. Birinin kullandığını bildiğin bir sözcüğü dene.
}
policies-shielded-name = { $count ->
    [one] { $name } ({ $count } mesaj)
   *[other] { $name } ({ $count } mesaj)
}
policies-shielded = { $count ->
    [one] { $count } güvenilen üye de bu kuralla eşleşti ve yalnızca itibarı sayesinde bağışık tutuldu: { $names }. Bu kural baskıncılar içinse, sıradan sohbeti yakalıyor.
   *[other] { $count } güvenilen üye de bu kuralla eşleşti ve yalnızca itibarları sayesinde bağışık tutuldu: { $names }. Bu kural baskıncılar içinse, sıradan sohbeti yakalıyor.
}
policies-unchecked = Burada denetlenmedi: { $rules }
policies-suspected = { $score } · şüpheli
policies-provable = { $score } · kanıtlanabilir
policies-checking = Gerçek geçmiş denetleniyor…
policies-preview = Gerçek geçmişte önizle
policies-enable = Bu politikayı etkinleştir
policies-preview-first = Etkinleştirmeden Önce Önizle
