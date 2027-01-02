### sl: machine-drafted, awaiting review by native speakers.

policies-relaxed = Sproščeno
    .desc = Opozori šele ob dveh zadetkih v enem sporočilu, z manjšo zanesljivostjo.

policies-balanced = Uravnoteženo
    .desc = Dovolj je en zadetek, z zanesljivostjo, ki jo določa predloga.

policies-strict = Strogo
    .desc = Dovolj je en zadetek, z večjo zanesljivostjo.

policies-sensitivity = Občutljivost

policies-sensitivity-intro = Občutljivost določa, koliko je potrebno, da se pravilo sproži, in kako zanesljiv je rezultat.

policies-sensitivity-relaxed = Sproščeno: dva zadetka v enem sporočilu, z manjšo zanesljivostjo.

policies-sensitivity-balanced = Uravnoteženo: en zadetek, z zanesljivostjo, ki jo določa predloga.

policies-sensitivity-strict = Strogo: en zadetek, z večjo zanesljivostjo.

policies-not-ready = Ta pravilnik še ni pripravljen.

policies-no-rules = Pred predogledom dodaj vsaj eno pravilo.

policies-no-domains = Eno od pravil nima nobene domene.

policies-no-words = Eno od pravil nima nobene besede.

policies-invalid = Ta pravilnik ni veljaven.

policies-save-failed = Pravilnika ni bilo mogoče shraniti

policies-builtin = Vectorjeve privzete nastavitve

policies-builtin-running = Spremlja valove napadov · deluje

policies-builtin-replaced = Zamenjuje ga tvoja različica spodaj.

policies-inspect = Poglej pravila

policies-active = { $count ->
    [one] { $count } pravilo · dejavno
    [two] { $count } pravili · dejavno
    [few] { $count } pravila · dejavno
   *[other] { $count } pravil · dejavno
}

policies-paused = { $count ->
    [one] { $count } pravilo · ustavljeno
    [two] { $count } pravili · ustavljeno
    [few] { $count } pravila · ustavljeno
   *[other] { $count } pravil · ustavljeno
}

policies-not-running = Ne deluje: { $reason }

policies-not-running-invalid = Ne deluje: neveljavno

policies-templates = Začni s predlogo

policies-catches = Ujame: { $example }

policies-after-another = samo če se je prej sprožilo drugo pravilo

policies-no-channels = Ta skupnost nima kanalov.

policies-loading-channels = Nalaganje kanalov …

policies-words-placeholder = ena beseda na vrstico

policies-spoiler-placeholder = Filter spojlerjev

policies-preview-failed = Ni pripravljeno: { $reason }

policies-preview-head = V zadnjih 7 dneh bi pravilnik označil { $count ->
    [one] <b>{ $count }</b> člana
    [two] <b>{ $count }</b> člana
    [few] <b>{ $count }</b> člane
   *[other] <b>{ $count }</b> članov
} in navedel { $cited ->
    [one] <b>{ $cited }</b> sporočilo
    [two] <b>{ $cited }</b> sporočili
    [few] <b>{ $cited }</b> sporočila
   *[other] <b>{ $cited }</b> sporočil
}.

policies-preview-nothing = { $count ->
    [one] Preverjeno je { $count } sporočilo in nič ni sprožilo pravila. To je običajno dobra novica, vendar predogled tako ne pove, ali pravilo res deluje. Poskusi z besedo, za katero veš, da jo je nekdo uporabil.
    [two] Preverjeni sta { $count } sporočili in nič ni sprožilo pravila. To je običajno dobra novica, vendar predogled tako ne pove, ali pravilo res deluje. Poskusi z besedo, za katero veš, da jo je nekdo uporabil.
    [few] Preverjena so { $count } sporočila in nič ni sprožilo pravila. To je običajno dobra novica, vendar predogled tako ne pove, ali pravilo res deluje. Poskusi z besedo, za katero veš, da jo je nekdo uporabil.
   *[other] Preverjenih je { $count } sporočil in nič ni sprožilo pravila. To je običajno dobra novica, vendar predogled tako ne pove, ali pravilo res deluje. Poskusi z besedo, za katero veš, da jo je nekdo uporabil.
}

policies-shielded-name = { $count ->
    [one] { $name } ({ $count } spor.)
    [two] { $name } ({ $count } spor.)
    [few] { $name } ({ $count } spor.)
   *[other] { $name } ({ $count } spor.)
}

policies-shielded = { $count ->
    [one] Temu pravilu ustreza tudi { $count } zaupanja vreden član, ki ga je rešil samo njegov ugled: { $names }. Če je pravilo namenjeno napadalcem, lovi običajne pogovore.
    [two] Temu pravilu ustrezata tudi { $count } zaupanja vredna člana, ki ju je rešil samo njun ugled: { $names }. Če je pravilo namenjeno napadalcem, lovi običajne pogovore.
    [few] Temu pravilu ustrezajo tudi { $count } zaupanja vredni člani, ki jih je rešil samo njihov ugled: { $names }. Če je pravilo namenjeno napadalcem, lovi običajne pogovore.
   *[other] Temu pravilu ustreza tudi { $count } zaupanja vrednih članov, ki jih je rešil samo njihov ugled: { $names }. Če je pravilo namenjeno napadalcem, lovi običajne pogovore.
}

policies-unchecked = Tu ni preverjeno: { $rules }

policies-suspected = { $score } · sumljivo

policies-provable = { $score } · dokazljivo

policies-checking = Preverjanje resnične zgodovine …

policies-preview = Predogled na resnični zgodovini

policies-enable = Vklopi ta pravilnik

policies-preview-first = Pred vklopom preveri predogled
