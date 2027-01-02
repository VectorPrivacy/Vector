### sv: machine-drafted, awaiting review by native speakers.

policies-relaxed = Avslappnad
    .desc = Två träffar i ett meddelande innan något händer, med lägre säkerhet.

policies-balanced = Balanserad
    .desc = En träff räcker, med mallens egen säkerhet.

policies-strict = Sträng
    .desc = En träff räcker, med högre säkerhet.

policies-sensitivity = Känslighet

policies-sensitivity-intro = Känsligheten styr hur mycket som krävs för att en regel ska slå till, och hur säkert resultatet är.

policies-sensitivity-relaxed = Avslappnad: två träffar i ett meddelande, med lägre säkerhet.

policies-sensitivity-balanced = Balanserad: en träff, med mallens egen säkerhet.

policies-sensitivity-strict = Sträng: en träff, med högre säkerhet.

policies-not-ready = Policyn är inte klar än.

policies-no-rules = Lägg till minst en regel innan du förhandsgranskar.

policies-no-domains = En av dina regler har inga domäner.

policies-no-words = En av dina regler har inga ord.

policies-invalid = Policyn är inte giltig.

policies-save-failed = Det gick inte att spara policyn

policies-builtin = Vectors standardregler

policies-builtin-running = Håller utkik efter raider · igång

policies-builtin-replaced = Ersatt av din egen version nedan.

policies-inspect = Visa reglerna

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

policies-after-another = slår bara till efter en annan regel

policies-no-channels = Communityn har inga kanaler.

policies-loading-channels = Laddar kanaler…

policies-words-placeholder = ett ord per rad

policies-spoiler-placeholder = Spoilerfilter

policies-preview-failed = Inte redo: { $reason }

policies-preview-head = De senaste 7 dagarna skulle den ha flaggat { $count ->
    [one] <b>{ $count }</b> medlem
   *[other] <b>{ $count }</b> medlemmar
} och hänvisat till { $cited ->
    [one] <b>{ $cited }</b> meddelande
   *[other] <b>{ $cited }</b> meddelanden
}.

policies-preview-nothing = { $count ->
    [one] { $count } meddelande kontrollerades och regeln slog aldrig till. Oftast är det goda nyheter, men då går det inte heller att se om regeln fungerar. Prova ett ord som du vet att någon har använt.
   *[other] { $count } meddelanden kontrollerades och regeln slog aldrig till. Oftast är det goda nyheter, men då går det inte heller att se om regeln fungerar. Prova ett ord som du vet att någon har använt.
}

policies-shielded-name = { $count ->
    [one] { $name } ({ $count } medd.)
   *[other] { $name } ({ $count } medd.)
}

policies-shielded = { $count ->
    [one] { $count } betrodd medlem matchade också regeln och klarade sig bara för att personen är betrodd: { $names }. Om regeln är till för raider fångar den vanliga samtal.
   *[other] { $count } betrodda medlemmar matchade också regeln och klarade sig bara för att de är betrodda: { $names }. Om regeln är till för raider fångar den vanliga samtal.
}

policies-unchecked = Kontrolleras inte här: { $rules }

policies-suspected = { $score } · misstänkt

policies-provable = { $score } · går att bevisa

policies-checking = Går igenom historiken…

policies-preview = Förhandsgranska med riktig historik

policies-enable = Slå på policyn

policies-preview-first = Förhandsgranska innan du slår på
