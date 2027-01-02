### tl: machine-drafted, awaiting review by native speakers.

## Sensitivity

policies-relaxed = Relaxed
    .desc = Dalawang tama sa isang mensahe bago may sabihin, na may mas mababang kumpiyansa.
policies-balanced = Balanced
    .desc = Sapat na ang isang tama, sa sariling kumpiyansa ng template na ito.
policies-strict = Strict
    .desc = Sapat na ang isang tama, na may mas mataas na kumpiyansa.
policies-sensitivity = Sensitivity
policies-sensitivity-intro = Itinatakda ng sensitivity kung gaano karami ang kailangan para tumama ang isang rule, at gaano katiyak ang resulta.
policies-sensitivity-relaxed = Relaxed: dalawang tama sa isang mensahe, na may mas mababang kumpiyansa.
policies-sensitivity-balanced = Balanced: isang tama, sa sariling kumpiyansa ng template.
policies-sensitivity-strict = Strict: isang tama, na may mas mataas na kumpiyansa.

## Why a policy can't be previewed yet

policies-not-ready = Hindi pa handa ang patakarang ito.
policies-no-rules = Magdagdag ng kahit isang rule bago mag-preview.
policies-no-domains = Walang domain ang isa sa mga rule mo.
policies-no-words = Walang salita ang isa sa mga rule mo.
policies-invalid = Hindi wasto ang patakarang ito.
policies-save-failed = Hindi ma-save ang patakaran

## The policy list

policies-builtin = Mga default ng Vector
policies-builtin-running = Nagbabantay sa mga raid wave · tumatakbo
policies-builtin-replaced = Pinalitan ng sarili mong bersyon sa ibaba.
policies-inspect = Tingnan ang mga rule
policies-active = { $count ->
    [one] { $count } rule · aktibo
   *[other] { $count } rule · aktibo
}
policies-paused = { $count ->
    [one] { $count } rule · naka-pause
   *[other] { $count } rule · naka-pause
}
policies-not-running = Hindi tumatakbo: { $reason }
policies-not-running-invalid = Hindi tumatakbo: di-wasto

## Templates and the editor

policies-templates = Magsimula sa template
policies-catches = Nahuhuli: { $example }
policies-after-another = pagkatapos lang mag-fire ng isa pang rule
policies-no-channels = Walang channel ang komunidad na ito.
policies-loading-channels = Nilo-load ang mga channel…
policies-words-placeholder = isang salita kada linya
policies-spoiler-placeholder = Spoiler filter

## The preview

policies-preview-failed = Hindi pa handa: { $reason }
policies-preview-head = Sa nakaraang 7 araw, ito sana ay nag-flag ng { $count ->
    [one] <b>{ $count }</b> miyembro
   *[other] <b>{ $count }</b> miyembro
} at nag-cite ng { $cited ->
    [one] <b>{ $cited }</b> mensahe
   *[other] <b>{ $cited }</b> mensahe
}.
policies-preview-nothing = { $count ->
    [one] Sinuri laban sa { $count } mensahe, at walang tumama sa rule na ito. Karaniwang magandang balita, pero ibig sabihin din na hindi masasabi ng preview kung gumagana ang rule. Subukan ang salitang alam mong ginamit ng isang tao.
   *[other] Sinuri laban sa { $count } mensahe, at walang tumama sa rule na ito. Karaniwang magandang balita, pero ibig sabihin din na hindi masasabi ng preview kung gumagana ang rule. Subukan ang salitang alam mong ginamit ng isang tao.
}
policies-shielded-name = { $count ->
    [one] { $name } ({ $count } msg)
   *[other] { $name } ({ $count } msg)
}
policies-shielded = { $count ->
    [one] { $count } pinagkakatiwalaang miyembro ang tumugma rin sa rule na ito at naligtas lang dahil sa katayuan niya: { $names }. Kung para sa mga raider ang rule na ito, nahuhuli nito ang ordinaryong usapan.
   *[other] { $count } pinagkakatiwalaang miyembro ang tumugma rin sa rule na ito at naligtas lang dahil sa katayuan nila: { $names }. Kung para sa mga raider ang rule na ito, nahuhuli nito ang ordinaryong usapan.
}
policies-unchecked = Hindi sinuri rito: { $rules }
policies-suspected = { $score } · pinaghihinalaan
policies-provable = { $score } · napatunayan
policies-checking = Sinusuri ang totoong kasaysayan…
policies-preview = I-preview sa totoong kasaysayan
policies-enable = I-enable ang patakarang ito
policies-preview-first = Mag-preview Bago I-enable
