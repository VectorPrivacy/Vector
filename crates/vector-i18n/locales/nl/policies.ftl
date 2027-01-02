### nl: machine-drafted, awaiting review by native speakers.

## Sensitivity

policies-relaxed = Soepel
    .desc = Pas na twee treffers in één bericht, en met minder zekerheid.
policies-balanced = Gemiddeld
    .desc = Eén treffer is genoeg, met de zekerheid van het sjabloon.
policies-strict = Streng
    .desc = Eén treffer is genoeg, met meer zekerheid.
policies-sensitivity = Gevoeligheid
policies-sensitivity-intro = De gevoeligheid bepaalt hoe snel een regel ingrijpt en hoe zeker het resultaat is.
policies-sensitivity-relaxed = Soepel: twee treffers in één bericht, met minder zekerheid.
policies-sensitivity-balanced = Gemiddeld: één treffer, met de zekerheid van het sjabloon.
policies-sensitivity-strict = Streng: één treffer, met meer zekerheid.

## Why a policy can't be previewed yet

policies-not-ready = Dit filter is nog niet klaar.
policies-no-rules = Voeg minstens één regel toe voordat je het voorbeeld bekijkt.
policies-no-domains = In een van je regels staan geen domeinen.
policies-no-words = In een van je regels staan geen woorden.
policies-invalid = Dit filter is niet geldig.
policies-save-failed = Filter opslaan mislukt

## The policy list

policies-builtin = Standaard van Vector
policies-builtin-running = Let op raids · actief
policies-builtin-replaced = Vervangen door je eigen versie hieronder.
policies-inspect = Regels bekijken
policies-active = { $count ->
    [one] { $count } regel · actief
   *[other] { $count } regels · actief
}
policies-paused = { $count ->
    [one] { $count } regel · gepauzeerd
   *[other] { $count } regels · gepauzeerd
}
policies-not-running = Niet actief: { $reason }
policies-not-running-invalid = Niet actief: ongeldig

## Templates and the editor

policies-templates = Begin met een sjabloon
policies-catches = Vindt: { $example }
policies-after-another = alleen als een andere regel al heeft ingegrepen
policies-no-channels = Deze community heeft geen kanalen.
policies-loading-channels = Kanalen laden…
policies-words-placeholder = één woord per regel
policies-spoiler-placeholder = Spoilerfilter

## The preview

policies-preview-failed = Niet klaar: { $reason }
policies-preview-head = In de afgelopen 7 dagen waren hiermee { $count ->
    [one] <b>{ $count }</b> lid
   *[other] <b>{ $count }</b> leden
} gemarkeerd, op basis van { $cited ->
    [one] <b>{ $cited }</b> bericht
   *[other] <b>{ $cited }</b> berichten
}.
policies-preview-nothing = { $count ->
    [one] { $count } bericht gecontroleerd en niets viel onder deze regel. Meestal goed nieuws, maar je weet zo ook niet of de regel werkt. Probeer een woord waarvan je weet dat iemand het heeft gebruikt.
   *[other] { $count } berichten gecontroleerd en niets viel onder deze regel. Meestal goed nieuws, maar je weet zo ook niet of de regel werkt. Probeer een woord waarvan je weet dat iemand het heeft gebruikt.
}
policies-shielded-name = { $count ->
    [one] { $name } ({ $count } ber.)
   *[other] { $name } ({ $count } ber.)
}
policies-shielded = { $count ->
    [one] { $count } vertrouwd lid viel ook onder deze regel, maar is vanwege de goede reputatie overgeslagen: { $names }. Is deze regel bedoeld tegen raids, dan raakt hij nu ook gewone gesprekken.
   *[other] { $count } vertrouwde leden vielen ook onder deze regel, maar zijn vanwege hun goede reputatie overgeslagen: { $names }. Is deze regel bedoeld tegen raids, dan raakt hij nu ook gewone gesprekken.
}
policies-unchecked = Hier niet gecontroleerd: { $rules }
policies-suspected = { $score } · vermoeden
policies-provable = { $score } · aantoonbaar
policies-checking = Berichtgeschiedenis controleren…
policies-preview = Voorbeeld met echte berichten
policies-enable = Filter aanzetten
policies-preview-first = Eerst voorbeeld bekijken
