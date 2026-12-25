### nb: machine-drafted, awaiting review by native speakers.
policies-relaxed = Avslappet
    .desc = Sier først fra etter to treff i samme melding, også ved lavere sikkerhet.
policies-balanced = Balansert
    .desc = Ett treff er nok, med sikkerheten malen bruker.
policies-strict = Streng
    .desc = Ett treff er nok, med høyere sikkerhet.
policies-sensitivity = Følsomhet
policies-sensitivity-intro = Følsomheten bestemmer hvor mye som skal til for å utløse en regel, og hvor sikkert resultatet er.
policies-sensitivity-relaxed = Avslappet: to treff i samme melding, også ved lavere sikkerhet.
policies-sensitivity-balanced = Balansert: ett treff, med sikkerheten malen bruker.
policies-sensitivity-strict = Streng: ett treff, med høyere sikkerhet.

policies-not-ready = Regelsettet er ikke klart ennå.
policies-no-rules = Legg til minst én regel før du ser forhåndsvisningen.
policies-no-domains = En av reglene dine mangler domener.
policies-no-words = En av reglene dine mangler ord.
policies-invalid = Regelsettet er ikke gyldig.
policies-save-failed = Kunne ikke lagre regelsettet

policies-builtin = Vectors standardregler
policies-builtin-running = Følger med på raid · kjører
policies-builtin-replaced = Erstattet av din egen versjon nedenfor.
policies-inspect = Se reglene
policies-active = { $count ->
    [one] { $count } regel · aktiv
   *[other] { $count } regler · aktive
}
policies-paused = { $count ->
    [one] { $count } regel · på pause
   *[other] { $count } regler · på pause
}
policies-not-running = Kjører ikke: { $reason }
policies-not-running-invalid = Kjører ikke: ugyldig

policies-templates = Start fra en mal
policies-catches = Fanger: { $example }
policies-after-another = bare etter at en annen regel har slått ut
policies-no-channels = Fellesskapet har ingen kanaler.
policies-loading-channels = Laster kanaler …
policies-words-placeholder = ett ord per linje
policies-spoiler-placeholder = Spoilerfilter

policies-preview-failed = Ikke klar: { $reason }
policies-preview-head = De siste 7 dagene ville dette ha flagget { $count ->
    [one] <b>{ $count }</b> medlem
   *[other] <b>{ $count }</b> medlemmer
} og vist til { $cited ->
    [one] <b>{ $cited }</b> melding
   *[other] <b>{ $cited }</b> meldinger
}.
policies-preview-nothing = { $count ->
    [one] Sjekket mot { $count } melding, og ingenting utløste regelen. Det er som regel gode nyheter, men da kan ikke forhåndsvisningen vise om regelen fungerer. Prøv et ord du vet at noen har brukt.
   *[other] Sjekket mot { $count } meldinger, og ingenting utløste regelen. Det er som regel gode nyheter, men da kan ikke forhåndsvisningen vise om regelen fungerer. Prøv et ord du vet at noen har brukt.
}
policies-shielded-name = { $count ->
    [one] { $name } ({ $count } melding)
   *[other] { $name } ({ $count } meldinger)
}
policies-shielded = { $count ->
    [one] { $count } pålitelig medlem traff også regelen og slapp bare unna fordi medlemmet er pålitelig: { $names }. Hvis regelen skal stoppe raid, fanger den vanlige samtaler.
   *[other] { $count } pålitelige medlemmer traff også regelen og slapp bare unna fordi de er pålitelige: { $names }. Hvis regelen skal stoppe raid, fanger den vanlige samtaler.
}
policies-unchecked = Ikke sjekket her: { $rules }
policies-suspected = { $score } · mistenkt
policies-provable = { $score } · kan bevises
policies-checking = Sjekker faktisk historikk …
policies-preview = Prøv på faktisk historikk
policies-enable = Slå på regelsettet
policies-preview-first = Se forhåndsvisningen før du slår det på
