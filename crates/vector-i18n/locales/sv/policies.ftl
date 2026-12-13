### sv: machine-drafted, awaiting review by native speakers.

policies-relaxed = Avslappnad
    .desc = Två träffar i ett meddelande innan något sägs, med lägre säkerhet.

policies-balanced = Balanserad
    .desc = En träff räcker, med mallens egen säkerhet.

policies-strict = Sträng
    .desc = En träff räcker, med högre säkerhet.

policies-sensitivity = Känslighet

policies-sensitivity-intro = Känsligheten avgör hur mycket som krävs för att utlösa en regel, och hur säkert resultatet är.

policies-sensitivity-relaxed = Avslappnad: två träffar i ett meddelande, med lägre säkerhet.

policies-sensitivity-balanced = Balanserad: en träff, med mallens egen säkerhet.

policies-sensitivity-strict = Sträng: en träff, med högre säkerhet.

policies-not-ready = Den här policyn är inte redo än.

policies-no-rules = Lägg till minst en regel innan du förhandsgranskar.

policies-no-domains = En av dina regler har inga domäner.

policies-no-words = En av dina regler har inga ord.

policies-invalid = Den här policyn är inte giltig.

policies-save-failed = Det gick inte att spara policyn

policies-builtin = Vectors standardregler

policies-builtin-running = Bevakar raidvågor · körs

policies-builtin-replaced = Ersatt av din egen version nedan.

policies-inspect = Se reglerna

policies-active = { $count ->
    [one] { $count } regel · aktiv
   *[other] { $count } regler · aktiva
}

policies-paused = { $count ->
    [one] { $count } regel · pausad
   *[other] { $count } regler · pausade
}

policies-not-running = Körs inte: { $reason }

policies-not-running-invalid = Körs inte: ogiltig

policies-templates = Börja från en mall

policies-catches = Fångar: { $example }

policies-after-another = utlöses bara efter en annan regel

policies-no-channels = Den här communityn har inga kanaler.

policies-loading-channels = Läser in kanaler…

policies-words-placeholder = ett ord per rad

policies-spoiler-placeholder = Spoilerfilter

policies-preview-failed = Inte redo: { $reason }

policies-preview-head = Under de senaste 7 dagarna skulle detta ha flaggat { $count ->
    [one] <b>{ $count }</b> medlem
   *[other] <b>{ $count }</b> medlemmar
} och hänvisat till { $cited ->
    [one] <b>{ $cited }</b> meddelande
   *[other] <b>{ $cited }</b> meddelanden
}.

policies-preview-nothing = { $count ->
    [one] Kontrollerat mot { $count } meddelande, och inget utlöste den här regeln. Oftast goda nyheter, men det betyder också att förhandsgranskningen inte kan säga om regeln fungerar. Prova ett ord som du vet att någon har använt.
   *[other] Kontrollerat mot { $count } meddelanden, och inget utlöste den här regeln. Oftast goda nyheter, men det betyder också att förhandsgranskningen inte kan säga om regeln fungerar. Prova ett ord som du vet att någon har använt.
}

policies-shielded-name = { $count ->
    [one] { $name } ({ $count } medd.)
   *[other] { $name } ({ $count } medd.)
}

policies-shielded = { $count ->
    [one] { $count } betrodd medlem matchade också den här regeln och skonades bara på grund av sitt anseende: { $names }. Om regeln är avsedd för raiders fångar den vanliga samtal.
   *[other] { $count } betrodda medlemmar matchade också den här regeln och skonades bara på grund av sitt anseende: { $names }. Om regeln är avsedd för raiders fångar den vanliga samtal.
}

policies-unchecked = Inte kontrollerat här: { $rules }

policies-suspected = { $score } · misstänkt

policies-provable = { $score } · bevisbar

policies-checking = Kontrollerar verklig historik…

policies-preview = Förhandsgranska på verklig historik

policies-enable = Aktivera den här policyn

policies-preview-first = Förhandsgranska innan du aktiverar
