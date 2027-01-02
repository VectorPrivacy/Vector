### az: machine-drafted, awaiting review by native speakers.

policies-relaxed = Yumşaq
    .desc = Yalnız bir mesajda iki uyğunluq olanda xəbər verir, əminlik dərəcəsi aşağıdır.

policies-balanced = Balanslı
    .desc = Bir uyğunluq kifayətdir, əminlik dərəcəsi şablondakı kimidir.

policies-strict = Sərt
    .desc = Bir uyğunluq kifayətdir, əminlik dərəcəsi yüksəkdir.

policies-sensitivity = Həssaslıq

policies-sensitivity-intro = Həssaslıq şərtin nə qədər asan işə düşəcəyini və nəticənin nə qədər əmin sayılacağını müəyyən edir.

policies-sensitivity-relaxed = Yumşaq: bir mesajda iki uyğunluq, aşağı əminlik.

policies-sensitivity-balanced = Balanslı: bir uyğunluq, şablonun öz əminliyi.

policies-sensitivity-strict = Sərt: bir uyğunluq, yüksək əminlik.

policies-not-ready = Bu qayda hələ hazır deyil.

policies-no-rules = Sınaqdan əvvəl ən azı bir şərt əlavə edin.

policies-no-domains = Şərtlərdən birində domen yoxdur.

policies-no-words = Şərtlərdən birində söz yoxdur.

policies-invalid = Bu qayda düzgün deyil.

policies-save-failed = Qaydanı saxlamaq mümkün olmadı

policies-builtin = Vector-un standart qaydaları

policies-builtin-running = Basqın dalğalarını izləyir · işləyir

policies-builtin-replaced = Aşağıdakı öz versiyanızla əvəz olunub.

policies-inspect = Şərtlərə bax

policies-active = { $count ->
    [one] { $count } şərt · aktiv
   *[other] { $count } şərt · aktiv
}

policies-paused = { $count ->
    [one] { $count } şərt · dayandırılıb
   *[other] { $count } şərt · dayandırılıb
}

policies-not-running = İşləmir: { $reason }

policies-not-running-invalid = İşləmir: düzgün deyil

policies-templates = Şablondan başla

policies-catches = Tutur: { $example }

policies-after-another = yalnız başqa şərt işə düşəndən sonra

policies-no-channels = Bu icmada kanal yoxdur.

policies-loading-channels = Kanallar yüklənir…

policies-words-placeholder = hər sətirdə bir söz

policies-spoiler-placeholder = Spoyler filtri

policies-preview-failed = Hazır deyil: { $reason }

policies-preview-head = Bu qayda son 7 gündə { $count ->
    [one] <b>{ $count }</b> üzvü
   *[other] <b>{ $count }</b> üzvü
} işarələyər və { $cited ->
    [one] <b>{ $cited }</b> mesajı
   *[other] <b>{ $cited }</b> mesajı
} əsas gətirərdi.

policies-preview-nothing = { $count ->
    [one] { $count } mesaj yoxlanıldı, heç biri bu qaydaya düşmədi. Adətən bu yaxşı xəbərdir, amma həm də o deməkdir ki, sınaq qaydanın işləyib-işləmədiyini göstərə bilmir. Kiminsə yazdığını bildiyiniz bir sözü yoxlayın.
   *[other] { $count } mesaj yoxlanıldı, heç biri bu qaydaya düşmədi. Adətən bu yaxşı xəbərdir, amma həm də o deməkdir ki, sınaq qaydanın işləyib-işləmədiyini göstərə bilmir. Kiminsə yazdığını bildiyiniz bir sözü yoxlayın.
}

policies-shielded-name = { $count ->
    [one] { $name } ({ $count } mesaj)
   *[other] { $name } ({ $count } mesaj)
}

policies-shielded = { $count ->
    [one] { $count } etibarlı üzv də bu qaydaya düşdü və onu yalnız icmadakı mövqeyi qorudu: { $names }. Qayda basqınçılar üçündürsə, adi söhbətləri də tutur.
   *[other] { $count } etibarlı üzv də bu qaydaya düşdü və onları yalnız icmadakı mövqeyi qorudu: { $names }. Qayda basqınçılar üçündürsə, adi söhbətləri də tutur.
}

policies-unchecked = Burada yoxlanmayıb: { $rules }

policies-suspected = { $score } · şübhəli

policies-provable = { $score } · sübut oluna bilən

policies-checking = Real tarixçə yoxlanılır…

policies-preview = Real tarixçədə sına

policies-enable = Bu qaydanı aktiv et

policies-preview-first = Aktiv etməzdən əvvəl sına
