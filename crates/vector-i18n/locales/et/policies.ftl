### et: machine-drafted, awaiting review by native speakers.

policies-relaxed = Leebe
    .desc = Annab märku alles siis, kui ühes sõnumis on kaks tabamust, ja lepib väiksema kindlusega.

policies-balanced = Tasakaalus
    .desc = Piisab ühest tabamusest, kindluse määrab mall.

policies-strict = Range
    .desc = Piisab ühest tabamusest, aga kindlus peab olema suurem.

policies-sensitivity = Tundlikkus

policies-sensitivity-intro = Tundlikkus määrab, kui palju on vaja, et reegel rakenduks, ja kui kindel tulemus on.

policies-sensitivity-relaxed = Leebe: kaks tabamust ühes sõnumis, väiksem kindlus.

policies-sensitivity-balanced = Tasakaalus: üks tabamus, kindluse määrab mall.

policies-sensitivity-strict = Range: üks tabamus, suurem kindlus.

policies-not-ready = See reeglistik pole veel valmis.

policies-no-rules = Eelvaateks lisa vähemalt üks reegel.

policies-no-domains = Ühes sinu reeglis pole ühtegi domeeni.

policies-no-words = Ühes sinu reeglis pole ühtegi sõna.

policies-invalid = See reeglistik ei kehti.

policies-save-failed = Reeglistikku ei õnnestunud salvestada

policies-builtin = Vectori vaikereeglid

policies-builtin-running = Hoiab silma peal reididel · töötab

policies-builtin-replaced = Selle asemel kasutatakse allpool sinu enda versiooni.

policies-inspect = Vaata reegleid

policies-active = { $count ->
    [one] { $count } reegel · töötab
   *[other] { $count } reeglit · töötab
}

policies-paused = { $count ->
    [one] { $count } reegel · peatatud
   *[other] { $count } reeglit · peatatud
}

policies-not-running = Ei tööta: { $reason }

policies-not-running-invalid = Ei tööta: vigane

policies-templates = Alusta mallist

policies-catches = Püüab kinni: { $example }

policies-after-another = alles siis, kui mõni teine reegel on rakendunud

policies-no-channels = Selles kogukonnas pole kanaleid.

policies-loading-channels = Kanalite laadimine…

policies-words-placeholder = üks sõna rea kohta

policies-spoiler-placeholder = Spoilerifilter

policies-preview-failed = Pole valmis: { $reason }

policies-preview-head = Viimase 7 päeva jooksul oleks märgitud { $count ->
    [one] <b>{ $count }</b> liige
   *[other] <b>{ $count }</b> liiget
} ja tõendina välja toodud { $cited ->
    [one] <b>{ $cited }</b> sõnum
   *[other] <b>{ $cited }</b> sõnumit
}.

policies-preview-nothing = { $count ->
    [one] Kontrollitud { $count } sõnum, reegel ei rakendunud kordagi. Enamasti on see hea uudis, aga siis ei saa eelvaade ka öelda, kas reegel töötab. Proovi sõna, mida keegi on kindlasti kasutanud.
   *[other] Kontrollitud { $count } sõnumit, reegel ei rakendunud kordagi. Enamasti on see hea uudis, aga siis ei saa eelvaade ka öelda, kas reegel töötab. Proovi sõna, mida keegi on kindlasti kasutanud.
}

policies-shielded-name = { $count ->
    [one] { $name } ({ $count } sõnum)
   *[other] { $name } ({ $count } sõnumit)
}

policies-shielded = { $count ->
    [one] Reeglile vastas ka { $count } usaldusväärne liige, keda päästis ainult tema staatus: { $names }. Kui reegel on mõeldud reidide vastu, püüab see kinni ka tavalist juttu.
   *[other] Reeglile vastas ka { $count } usaldusväärset liiget, keda päästis ainult nende staatus: { $names }. Kui reegel on mõeldud reidide vastu, püüab see kinni ka tavalist juttu.
}

policies-unchecked = Siin kontrollimata: { $rules }

policies-suspected = { $score } · kahtlus

policies-provable = { $score } · tõendatav

policies-checking = Tegeliku sõnumiajaloo kontrollimine…

policies-preview = Proovi tegeliku sõnumiajaloo peal

policies-enable = Lülita see reeglistik sisse

policies-preview-first = Enne sisselülitamist vaata eelvaadet
