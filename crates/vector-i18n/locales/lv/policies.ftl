### lv: machine-drafted, awaiting review by native speakers.

policies-relaxed = Iecietīgi
    .desc = Nostrādā tikai pēc divām sakritībām vienā ziņā, ar zemāku pārliecību.

policies-balanced = Līdzsvaroti
    .desc = Pietiek ar vienu sakritību, pārliecība – kā norādīts veidnē.

policies-strict = Stingri
    .desc = Pietiek ar vienu sakritību, ar augstāku pārliecību.

policies-sensitivity = Jutība

policies-sensitivity-intro = Jutība nosaka, cik daudz vajag, lai noteikums nostrādātu, un cik drošs ir rezultāts.

policies-sensitivity-relaxed = Iecietīgi: divas sakritības vienā ziņā, zemāka pārliecība.

policies-sensitivity-balanced = Līdzsvaroti: viena sakritība, pārliecība kā veidnē.

policies-sensitivity-strict = Stingri: viena sakritība, augstāka pārliecība.

policies-not-ready = Šī politika vēl nav gatava.

policies-no-rules = Pirms priekšskatīšanas pievieno vismaz vienu noteikumu.

policies-no-domains = Vienā no noteikumiem nav neviena domēna.

policies-no-words = Vienā no noteikumiem nav neviena vārda.

policies-invalid = Šī politika nav derīga.

policies-save-failed = Neizdevās saglabāt politiku

policies-builtin = Vector noklusējums

policies-builtin-running = Uzmana reidus · darbojas

policies-builtin-replaced = Aizstāts ar tavu versiju zemāk.

policies-inspect = Skatīt noteikumus

policies-active = { $count ->
    [zero] { $count } noteikumu · darbojas
    [one] { $count } noteikums · darbojas
   *[other] { $count } noteikumi · darbojas
}

policies-paused = { $count ->
    [zero] { $count } noteikumu · pauzēts
    [one] { $count } noteikums · pauzēts
   *[other] { $count } noteikumi · pauzēts
}

policies-not-running = Nedarbojas: { $reason }

policies-not-running-invalid = Nedarbojas: nav derīga

policies-templates = Sāc ar veidni

policies-catches = Pamana: { $example }

policies-after-another = tikai tad, ja nostrādājis cits noteikums

policies-no-channels = Šajā kopienā nav kanālu.

policies-loading-channels = Ielādē kanālus…

policies-words-placeholder = katrā rindā viens vārds

policies-spoiler-placeholder = Spoileru filtrs

policies-preview-failed = Nav gatava: { $reason }

policies-preview-head = Pēdējās 7 dienās šī politika būtu atzīmējusi { $count ->
    [zero] <b>{ $count }</b> dalībniekus
    [one] <b>{ $count }</b> dalībnieku
   *[other] <b>{ $count }</b> dalībniekus
} un norādījusi uz { $cited ->
    [zero] <b>{ $cited }</b> ziņām
    [one] <b>{ $cited }</b> ziņu
   *[other] <b>{ $cited }</b> ziņām
}.

policies-preview-nothing = { $count ->
    [zero] Pārbaudītas { $count } ziņas, un nevienā šis noteikums nenostrādāja. Parasti tā ir laba ziņa, taču tas arī nozīmē, ka priekšskatījums nevar pateikt, vai noteikums vispār darbojas. Pamēģini vārdu, ko kāds noteikti ir lietojis.
    [one] Pārbaudīta { $count } ziņa, un šis noteikums nenostrādāja. Parasti tā ir laba ziņa, taču tas arī nozīmē, ka priekšskatījums nevar pateikt, vai noteikums vispār darbojas. Pamēģini vārdu, ko kāds noteikti ir lietojis.
   *[other] Pārbaudītas { $count } ziņas, un nevienā šis noteikums nenostrādāja. Parasti tā ir laba ziņa, taču tas arī nozīmē, ka priekšskatījums nevar pateikt, vai noteikums vispār darbojas. Pamēģini vārdu, ko kāds noteikti ir lietojis.
}

policies-shielded-name = { $count ->
    [zero] { $name } ({ $count } ziņu)
    [one] { $name } ({ $count } ziņa)
   *[other] { $name } ({ $count } ziņas)
}

policies-shielded = { $count ->
    [zero] Šis noteikums nostrādāja arī pret { $count } uzticamiem dalībniekiem, un viņus pasargāja tikai šis statuss: { $names }. Ja noteikums domāts uzbrucējiem, tas ķer arī parastas sarunas.
    [one] Šis noteikums nostrādāja arī pret { $count } uzticamu dalībnieku, un no sekām pasargāja tikai šis statuss: { $names }. Ja noteikums domāts uzbrucējiem, tas ķer arī parastas sarunas.
   *[other] Šis noteikums nostrādāja arī pret { $count } uzticamiem dalībniekiem, un viņus pasargāja tikai šis statuss: { $names }. Ja noteikums domāts uzbrucējiem, tas ķer arī parastas sarunas.
}

policies-unchecked = Šeit nav pārbaudīts: { $rules }

policies-suspected = { $score } · aizdomas

policies-provable = { $score } · pierādāms

policies-checking = Pārbauda īsto vēsturi…

policies-preview = Priekšskatīt ar īsto vēsturi

policies-enable = Ieslēgt šo politiku

policies-preview-first = Pirms ieslēgšanas priekšskatīt
