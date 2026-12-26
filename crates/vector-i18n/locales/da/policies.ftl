### da: machine-drafted, awaiting review by native speakers.
policies-relaxed = Afslappet
    .desc = To træffere i én besked, før der sker noget, med lavere sikkerhed.
policies-balanced = Afbalanceret
    .desc = Én træffer er nok, med skabelonens egen sikkerhed.
policies-strict = Streng
    .desc = Én træffer er nok, med højere sikkerhed.
policies-sensitivity = Følsomhed
policies-sensitivity-intro = Følsomheden bestemmer, hvor meget der skal til for at udløse en regel, og hvor sikkert resultatet er.
policies-sensitivity-relaxed = Afslappet: to træffere i én besked, med lavere sikkerhed.
policies-sensitivity-balanced = Afbalanceret: én træffer, med skabelonens egen sikkerhed.
policies-sensitivity-strict = Streng: én træffer, med højere sikkerhed.

policies-not-ready = Regelsættet er ikke klar endnu.
policies-no-rules = Tilføj mindst én regel, før du forhåndsviser.
policies-no-domains = En af dine regler har ingen domæner.
policies-no-words = En af dine regler har ingen ord.
policies-invalid = Regelsættet er ikke gyldigt.
policies-save-failed = Kunne ikke gemme regelsættet

policies-builtin = Vectors standardregler
policies-builtin-running = Holder øje med raids · kører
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
policies-after-another = kun når en anden regel er udløst
policies-no-channels = Fællesskabet har ingen kanaler.
policies-loading-channels = Indlæser kanaler…
policies-words-placeholder = ét ord pr. linje
policies-spoiler-placeholder = Spoilerfilter

policies-preview-failed = Ikke klar: { $reason }
policies-preview-head = De seneste 7 dage ville dette have markeret { $count ->
    [one] <b>{ $count }</b> medlem
   *[other] <b>{ $count }</b> medlemmer
} ud fra { $cited ->
    [one] <b>{ $cited }</b> besked
   *[other] <b>{ $cited }</b> beskeder
}.
policies-preview-nothing = { $count ->
    [one] { $count } besked er tjekket, og intet udløste reglen. Det er som regel godt nyt, men så kan forhåndsvisningen heller ikke sige, om reglen virker. Prøv et ord, du ved, at nogen har brugt.
   *[other] { $count } beskeder er tjekket, og intet udløste reglen. Det er som regel godt nyt, men så kan forhåndsvisningen heller ikke sige, om reglen virker. Prøv et ord, du ved, at nogen har brugt.
}
policies-shielded-name = { $count ->
    [one] { $name } ({ $count } besked)
   *[other] { $name } ({ $count } beskeder)
}
policies-shielded = { $count ->
    [one] { $count } betroet medlem blev også ramt af reglen og slap kun på grund af sin status: { $names }. Hvis reglen er til for at stoppe raids, fanger den almindelig samtale.
   *[other] { $count } betroede medlemmer blev også ramt af reglen og slap kun på grund af deres status: { $names }. Hvis reglen er til for at stoppe raids, fanger den almindelig samtale.
}
policies-unchecked = Ikke tjekket her: { $rules }
policies-suspected = { $score } · mistænkt
policies-provable = { $score } · kan bevises
policies-checking = Tjekker den rigtige historik…
policies-preview = Prøv på den rigtige historik
policies-enable = Slå regelsættet til
policies-preview-first = Se forhåndsvisning først
