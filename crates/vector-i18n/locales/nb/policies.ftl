policies-relaxed = Avslappet
    .desc = To treff i én melding før den sier noe, med lavere sikkerhet.
policies-balanced = Balansert
    .desc = Ett treff er nok, med malens egen sikkerhet.
policies-strict = Streng
    .desc = Ett treff er nok, med høyere sikkerhet.
policies-sensitivity = Følsomhet
policies-sensitivity-intro = Følsomheten bestemmer hvor lite som skal til for å utløse en regel, og hvor sikkert resultatet er.
policies-sensitivity-relaxed = Avslappet: to treff i én melding, med lavere sikkerhet.
policies-sensitivity-balanced = Balansert: ett treff, med malens egen sikkerhet.
policies-sensitivity-strict = Streng: ett treff, med høyere sikkerhet.

policies-not-ready = Denne retningslinjen er ikke klar ennå.
policies-no-rules = Legg til minst én regel før du forhåndsviser.
policies-no-domains = En av reglene dine har ingen domener.
policies-no-words = En av reglene dine har ingen ord.
policies-invalid = Denne retningslinjen er ikke gyldig.
policies-save-failed = Kunne ikke lagre retningslinjen

policies-builtin = Vectors standardinnstillinger
policies-builtin-running = Overvåker raidbølger · kjører
policies-builtin-replaced = Erstattet av din egen versjon nedenfor.
policies-inspect = Se reglene
policies-active = { $count ->
    [one] { $count } regel · aktiv
   *[other] { $count } regler · aktive
}
policies-paused = { $count ->
    [one] { $count } regel · satt på pause
   *[other] { $count } regler · satt på pause
}
policies-not-running = Kjører ikke: { $reason }
policies-not-running-invalid = Kjører ikke: ugyldig

policies-templates = Start fra en mal
policies-catches = Fanger opp: { $example }
policies-after-another = utløses først etter en annen regel
policies-no-channels = Dette fellesskapet har ingen kanaler.
policies-loading-channels = Laster kanaler …
policies-words-placeholder = ett ord per linje
policies-spoiler-placeholder = Spoilerfilter

policies-preview-failed = Ikke klar: { $reason }
policies-preview-head = Over de siste 7 dagene ville dette ha markert { $count ->
    [one] <b>{ $count }</b> medlem
   *[other] <b>{ $count }</b> medlemmer
} og vist til { $cited ->
    [one] <b>{ $cited }</b> melding
   *[other] <b>{ $cited }</b> meldinger
}.
policies-preview-nothing = { $count ->
    [one] Sjekket mot { $count } melding, og ingenting utløste denne regelen. Vanligvis gode nyheter, men det betyr også at forhåndsvisningen ikke kan si om regelen fungerer. Prøv et ord du vet at noen har brukt.
   *[other] Sjekket mot { $count } meldinger, og ingenting utløste denne regelen. Vanligvis gode nyheter, men det betyr også at forhåndsvisningen ikke kan si om regelen fungerer. Prøv et ord du vet at noen har brukt.
}
policies-shielded-name = { $count ->
    [one] { $name } ({ $count } melding)
   *[other] { $name } ({ $count } meldinger)
}
policies-shielded = { $count ->
    [one] { $count } pålitelig medlem traff også denne regelen og ble bare spart på grunn av sin status: { $names }. Hvis regelen er ment for raidere, fanger den opp vanlig samtale.
   *[other] { $count } pålitelige medlemmer traff også denne regelen og ble bare spart på grunn av sin status: { $names }. Hvis regelen er ment for raidere, fanger den opp vanlig samtale.
}
policies-unchecked = Ikke sjekket her: { $rules }
policies-suspected = { $score } · mistenkt
policies-provable = { $score } · bevisbart
policies-checking = Sjekker ekte historikk …
policies-preview = Forhåndsvis på ekte historikk
policies-enable = Aktiver denne retningslinjen
policies-preview-first = Forhåndsvis før aktivering
