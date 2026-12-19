### nl: machine-drafted, awaiting review by native speakers.

## Sensitivity

policies-relaxed = Soepel
    .desc = Twee treffers in één bericht voordat er iets wordt gezegd, met lagere zekerheid.
policies-balanced = Gebalanceerd
    .desc = Eén treffer is genoeg, met de eigen zekerheid van deze sjabloon.
policies-strict = Streng
    .desc = Eén treffer is genoeg, met hogere zekerheid.
policies-sensitivity = Gevoeligheid
policies-sensitivity-intro = Gevoeligheid bepaalt hoeveel er nodig is om een regel te activeren en hoe zeker het resultaat is.
policies-sensitivity-relaxed = Soepel: twee treffers in één bericht, met lagere zekerheid.
policies-sensitivity-balanced = Gebalanceerd: één treffer, met de eigen zekerheid van de sjabloon.
policies-sensitivity-strict = Streng: één treffer, met hogere zekerheid.

## Why a policy can't be previewed yet

policies-not-ready = Dit beleid is nog niet klaar.
policies-no-rules = Voeg minstens één regel toe voordat je een voorbeeld bekijkt.
policies-no-domains = Een van je regels bevat geen domeinen.
policies-no-words = Een van je regels bevat geen woorden.
policies-invalid = Dit beleid is niet geldig.
policies-save-failed = Kon het beleid niet opslaan

## The policy list

policies-builtin = Standaardinstellingen van Vector
policies-builtin-running = Let op raidgolven · actief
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
policies-not-running = Draait niet: { $reason }
policies-not-running-invalid = Draait niet: ongeldig

## Templates and the editor

policies-templates = Begin met een sjabloon
policies-catches = Vangt: { $example }
policies-after-another = pas nadat een andere regel is afgegaan
policies-no-channels = Deze community heeft geen kanalen.
policies-loading-channels = Kanalen laden…
policies-words-placeholder = één woord per regel
policies-spoiler-placeholder = Spoilerfilter

## The preview

policies-preview-failed = Niet klaar: { $reason }
policies-preview-head = In de afgelopen 7 dagen zou dit { $count ->
    [one] <b>{ $count }</b> lid
   *[other] <b>{ $count }</b> leden
} hebben gemarkeerd en { $cited ->
    [one] <b>{ $cited }</b> bericht
   *[other] <b>{ $cited }</b> berichten
} hebben aangehaald.
policies-preview-nothing = { $count ->
    [one] Gecontroleerd op { $count } bericht en niets activeerde deze regel. Meestal goed nieuws, maar het betekent ook dat het voorbeeld niet kan zeggen of de regel werkt. Probeer een woord waarvan je weet dat iemand het heeft gebruikt.
   *[other] Gecontroleerd op { $count } berichten en niets activeerde deze regel. Meestal goed nieuws, maar het betekent ook dat het voorbeeld niet kan zeggen of de regel werkt. Probeer een woord waarvan je weet dat iemand het heeft gebruikt.
}
policies-shielded-name = { $count ->
    [one] { $name } ({ $count } ber.)
   *[other] { $name } ({ $count } ber.)
}
policies-shielded = { $count ->
    [one] { $count } vertrouwd lid kwam ook overeen met deze regel en werd alleen door hun aanzien gespaard: { $names }. Als deze regel voor raiders bedoeld is, vangt hij gewone gesprekken.
   *[other] { $count } vertrouwde leden kwamen ook overeen met deze regel en werden alleen door hun aanzien gespaard: { $names }. Als deze regel voor raiders bedoeld is, vangt hij gewone gesprekken.
}
policies-unchecked = Hier niet gecontroleerd: { $rules }
policies-suspected = { $score } · vermoed
policies-provable = { $score } · aantoonbaar
policies-checking = Echte geschiedenis controleren…
policies-preview = Voorbeeld op echte geschiedenis
policies-enable = Dit beleid inschakelen
policies-preview-first = Eerst voorbeeld bekijken
