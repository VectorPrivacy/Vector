### nn: machine-drafted, awaiting review by native speakers.

policies-relaxed = Romsleg
    .desc = Seier frå først ved to treff i éi melding, og resultatet er mindre sikkert.

policies-balanced = Balansert
    .desc = Eitt treff er nok, og malen avgjer kor sikkert resultatet er.

policies-strict = Streng
    .desc = Eitt treff er nok, og resultatet er sikrare.

policies-sensitivity = Følsemd

policies-sensitivity-intro = Følsemda avgjer kor mykje som skal til for å løyse ut ein regel, og kor sikkert resultatet er.

policies-sensitivity-relaxed = Romsleg: to treff i éi melding, og mindre sikkert resultat.

policies-sensitivity-balanced = Balansert: eitt treff, og malen avgjer kor sikkert resultatet er.

policies-sensitivity-strict = Streng: eitt treff, og sikrare resultat.

policies-not-ready = Dette regelsettet er ikkje klart enno.

policies-no-rules = Legg til minst éin regel før du førehandsviser.

policies-no-domains = Ein av reglane dine manglar domene.

policies-no-words = Ein av reglane dine manglar ord.

policies-invalid = Dette regelsettet er ikkje gyldig.

policies-save-failed = Klarte ikkje å lagre regelsettet

policies-builtin = Standard i Vector

policies-builtin-running = Ser etter raid · køyrer

policies-builtin-replaced = Erstatta av din eigen versjon nedanfor.

policies-inspect = Sjå reglane

policies-active = { $count ->
    [one] { $count } regel · aktiv
   *[other] { $count } reglar · aktive
}

policies-paused = { $count ->
    [one] { $count } regel · på pause
   *[other] { $count } reglar · på pause
}

policies-not-running = Køyrer ikkje: { $reason }

policies-not-running-invalid = Køyrer ikkje: ugyldig

policies-templates = Start med ein mal

policies-catches = Fangar opp: { $example }

policies-after-another = berre etter at ein annan regel har slått til

policies-no-channels = Dette fellesskapet har ingen kanalar.

policies-loading-channels = Lastar kanalar…

policies-words-placeholder = eitt ord per linje

policies-spoiler-placeholder = Spoilerfilter

policies-preview-failed = Ikkje klart: { $reason }

policies-preview-head = Dei siste 7 dagane ville dette ha flagga { $count ->
    [one] <b>{ $count }</b> medlem
   *[other] <b>{ $count }</b> medlemer
} og vist til { $cited ->
    [one] <b>{ $cited }</b> melding
   *[other] <b>{ $cited }</b> meldingar
}.

policies-preview-nothing = { $count ->
    [one] Sjekka mot { $count } melding, og ingenting løyste ut regelen. Det er som regel gode nyheiter, men det betyr òg at førehandsvisinga ikkje kan seie om regelen verkar. Prøv eit ord du veit at nokon har brukt.
   *[other] Sjekka mot { $count } meldingar, og ingenting løyste ut regelen. Det er som regel gode nyheiter, men det betyr òg at førehandsvisinga ikkje kan seie om regelen verkar. Prøv eit ord du veit at nokon har brukt.
}

policies-shielded-name = { $count ->
    [one] { $name } ({ $count } melding)
   *[other] { $name } ({ $count } meldingar)
}

policies-shielded = { $count ->
    [one] { $count } medlem med tillit blei òg råka av regelen, og slapp unna berre på grunn av tilliten: { $names }. Er regelen meint for raid, fangar han opp vanleg prat.
   *[other] { $count } medlemer med tillit blei òg råka av regelen, og slapp unna berre på grunn av tilliten: { $names }. Er regelen meint for raid, fangar han opp vanleg prat.
}

policies-unchecked = Ikkje sjekka her: { $rules }

policies-suspected = { $score } · mistenkt

policies-provable = { $score } · kan provast

policies-checking = Sjekkar mot tidlegare meldingar…

policies-preview = Prøv mot tidlegare meldingar

policies-enable = Slå på dette regelsettet

policies-preview-first = Førehandsvis før du slår på
