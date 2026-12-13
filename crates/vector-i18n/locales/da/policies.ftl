policies-relaxed = Afslappet
    .desc = To træffere i én besked, før den siger noget, med lavere sikkerhed.
policies-balanced = Afbalanceret
    .desc = Én trækker er nok, med denne skabelons egen sikkerhed.
policies-strict = Streng
    .desc = Én trækker er nok, med højere sikkerhed.
policies-sensitivity = Følsomhed
policies-sensitivity-intro = Følsomheden bestemmer, hvor lidt der skal til for at udløse en regel, og hvor sikkert resultatet er.
policies-sensitivity-relaxed = Afslappet: to træffere i én besked, med lavere sikkerhed.
policies-sensitivity-balanced = Afbalanceret: én træffer, med skabelonens egen sikkerhed.
policies-sensitivity-strict = Streng: én træffer, med højere sikkerhed.

policies-not-ready = Denne politik er ikke klar endnu.
policies-no-rules = Tilføj mindst én regel, før du forhåndsviser.
policies-no-domains = En af dine regler har ingen domæner.
policies-no-words = En af dine regler har ingen ord.
policies-invalid = Denne politik er ikke gyldig.
policies-save-failed = Kunne ikke gemme politikken

policies-builtin = Vectors standarder
policies-builtin-running = Holder øje med raid-bølger · kører
policies-builtin-replaced = Erstattet af din egen version nedenfor.
policies-inspect = Se reglerne
policies-active = { $count ->
    [one] { $count } regel · aktiv
   *[other] { $count } regler · aktive
}
policies-paused = { $count ->
    [one] { $count } regel · sat på pause
   *[other] { $count } regler · sat på pause
}
policies-not-running = Kører ikke: { $reason }
policies-not-running-invalid = Kører ikke: ugyldig

policies-templates = Start fra en skabelon
policies-catches = Fanger: { $example }
policies-after-another = kun efter en anden regel udløses
policies-no-channels = Dette fællesskab har ingen kanaler.
policies-loading-channels = Indlæser kanaler…
policies-words-placeholder = ét ord pr. linje
policies-spoiler-placeholder = Spoilerfilter

policies-preview-failed = Ikke klar: { $reason }
policies-preview-head = I de seneste 7 dage ville dette have markeret { $count ->
    [one] <b>{ $count }</b> medlem
   *[other] <b>{ $count }</b> medlemmer
} og citeret { $cited ->
    [one] <b>{ $cited }</b> besked
   *[other] <b>{ $cited }</b> beskeder
}.
policies-preview-nothing = { $count ->
    [one] Tjekket mod { $count } besked, og intet udløste denne regel. Det er som regel gode nyheder, men det betyder også, at forhåndsvisningen ikke kan fortælle, om reglen virker. Prøv et ord, du ved, at nogen har brugt.
   *[other] Tjekket mod { $count } beskeder, og intet udløste denne regel. Det er som regel gode nyheder, men det betyder også, at forhåndsvisningen ikke kan fortælle, om reglen virker. Prøv et ord, du ved, at nogen har brugt.
}
policies-shielded-name = { $count ->
    [one] { $name } ({ $count } besked)
   *[other] { $name } ({ $count } beskeder)
}
policies-shielded = { $count ->
    [one] { $count } betroet medlem passede også på denne regel og blev kun skånet på grund af sit omdømme: { $names }. Hvis reglen er beregnet til raidere, fanger den almindelig samtale.
   *[other] { $count } betroede medlemmer passede også på denne regel og blev kun skånet på grund af deres omdømme: { $names }. Hvis reglen er beregnet til raidere, fanger den almindelig samtale.
}
policies-unchecked = Ikke tjekket her: { $rules }
policies-suspected = { $score } · mistænkt
policies-provable = { $score } · bevisbar
policies-checking = Tjekker rigtig historik…
policies-preview = Forhåndsvis på rigtig historik
policies-enable = Slå denne politik til
policies-preview-first = Forhåndsvis, før du slår til
