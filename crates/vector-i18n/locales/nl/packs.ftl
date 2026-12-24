### nl: machine-drafted, awaiting review by native speakers.

## A pack's menu in the emoji picker

packs-share = Pakket delen
packs-edit = Pakket bewerken
packs-remove = Pakket verwijderen

## An emoji's menu while making a pack

packs-emoji-rename = Emoji hernoemen
packs-emoji-delete = Emoji verwijderen

## Adding and removing packs

packs-remove-failed = Pakket verwijderen mislukt
packs-add-failed = Pakket toevoegen mislukt
packs-equipped = Pakket toegevoegd
packs-full-title = Je pakketten zitten vol!
packs-full-text = Je kunt maximaal { $max } pakketten tegelijk gebruiken. Verwijder er een om een ander toe te voegen.
packs-full-hint = Verwijder eerst een pakket.

## Making or editing a pack.

packs-name-placeholder = Pakketnaam
packs-save = Pakket opslaan
packs-upload = Emoji uploaden
packs-upload-drop = of sleep bestanden, een map of een zip hierheen
packs-upload-many = kies er meerdere, of een zip
packs-upload-full = Maximum van { $max } bereikt
packs-icon-gone = Dit pakketpictogram is niet meer beschikbaar (misschien is het verwijderd).
packs-emoji-gone = Deze emoji is niet meer beschikbaar (misschien is die verwijderd).
packs-got-it = Begrepen
packs-try-again = Opnieuw proberen
packs-error-title = Probeer het opnieuw.
packs-skip = Overslaan
packs-discard = Weggooien
packs-delete = Verwijderen

## Naming an emoji

packs-name-title = Geef deze emoji een naam
packs-shortcode-rules = Alleen letters, cijfers en underscores.
packs-name-progress = { $done } van { $total }
packs-shortcode-used = :{ $shortcode }: bestaat al in dit pakket.
packs-shortcode-taken = Oeps! Die naam bestaat al!
packs-shortcode-taken-text = Een andere emoji in dit pakket heet al :{ $shortcode }:. Kies een andere naam.
packs-shortcode-taken-title = Dubbele shortcode.

## Adding images

packs-crop-failed = Oeps! Bijsnijden mislukt!
packs-too-big = Oeps! Bestand te groot!
packs-too-big-text = Deze afbeelding is niet kleiner te krijgen dan 256 KB. Probeer een kleinere of eenvoudigere.
packs-crop-too-big = Oeps! Te groot na bijsnijden!
packs-crop-too-big-text = Door het bijsnijden is de afbeelding groter geworden dan 256 KB. Probeer een afbeelding die al vierkant is, of maak hem eerst wat kleiner.
packs-crop-too-big-title = Bijsnijden maakte het te groot.
packs-bad-format = Oeps! Dit formaat werkt niet!
packs-bad-format-text = Gebruik PNG, JPG, GIF of WebP.
packs-unreadable = Oeps! Dat is niet te lezen!
packs-unreadable-text = { $count ->
    [one] Die afbeelding kan niet worden geïmporteerd. Probeer PNG, JPG, GIF of WebP.
   *[other] { $count } afbeeldingen kunnen niet worden geïmporteerd. Probeer PNG, JPG, GIF of WebP.
}
packs-unreadable-title = Afbeelding niet ondersteund.

## An emoji that can't be used any more

packs-emoji-large = Oeps! Emoji te groot!
packs-emoji-large-text = Deze emoji is groter dan 1 MB en kan niet worden gebruikt. Verwijder hem en upload een gecomprimeerde versie van minder dan 1 MB.
packs-emoji-large-title = Comprimeren en opnieuw uploaden.
packs-emoji-unavailable = Oeps! Emoji niet beschikbaar!
packs-emoji-unavailable-text = Deze emoji staat niet meer op de server. Verwijder hem en upload hem opnieuw, dan werkt hij weer.
packs-emoji-unavailable-title = Verwijderen en opnieuw uploaden.

## Saving

packs-need-emoji = Oeps! Voeg eerst een emoji toe!
packs-need-emoji-text = Een pakket heeft minstens één emoji nodig. Voeg er een toe om het op te slaan, of verwijder het concept.
packs-need-name = Oeps! Geef je pakket eerst een naam!
packs-need-name-text = Geef het een naam om het op te slaan, of verwijder het concept.
packs-need-shortcodes = Oeps! Je emoji's hebben nog geen naam!
packs-need-shortcodes-text = Geef elke emoji een naam en sla dan op.
packs-save-failed = Pakket opslaan mislukt
packs-save-failed-text = Je emoji's zijn veilig, je bent niets kwijt. Een upload is niet afgerond, meestal door een korte netwerkstoring. Tik op Klaar om het opnieuw te proberen.
packs-save-failed-title = Je werk is bewaard.

## Discarding or deleting a pack

packs-discard-title = Dit pakket weggooien?
packs-discard-text = Dit pakket is nog niet opgeslagen. Je raakt de toegevoegde emoji's kwijt.
packs-delete-title = Dit pakket verwijderen?
packs-delete-text = Hiermee verwijder je de emojibestanden definitief van je mediaservers en het pakket van Nostr. Dit kun je niet ongedaan maken.
packs-deleting = Pakket verwijderen
packs-deleting-files = { $count ->
    [one] { $count } bestand van mediaservers verwijderen…
   *[other] { $count } bestanden van mediaservers verwijderen…
}
packs-deleting-nostr = Van Nostr verwijderen…
packs-deleting-emoji = Emoji { $done } van { $total } van mediaservers verwijderen…
packs-deleting-icon = Pakketpictogram verwijderen ({ $done } van { $total })…
packs-deleting-orphans = { $count ->
    [one] { $count } los bestand opruimen…
   *[other] { $count } losse bestanden opruimen…
}
packs-deleting-pack = Pakket van Nostr verwijderen…

## A pack's card and details

packs-loading = Pakket laden…
packs-unavailable = Pakket niet beschikbaar
packs-fetch-failed = Ophalen mislukt
packs-untitled = Naamloos
packs-empty = Leeg pakket
packs-removing = Verwijderen…
packs-adding = Toevoegen…
packs-card-remove = Verwijderen
packs-add-pack = Pakket toevoegen
packs-copy-share-link = Deellink kopiëren
packs-details-count = { $count ->
    [one] <b>{ $count }</b> emoji
   *[other] <b>{ $count }</b> emoji's
}
packs-emoji-count = { $count ->
    [one] { $count } emoji
   *[other] { $count } emoji's
}

## Why an emoji or pack couldn't be uploaded

packs-image-unreadable = Kan de afbeelding niet lezen (beschadigd of geen ondersteund formaat)
packs-file-too-large = Het bestand is { $size } KB, maximaal { $max } KB is toegestaan.
packs-file-empty = Het bestand is leeg.
packs-no-media-servers = Geen Blossom-servers ingesteld.
packs-needs-emoji = Een pakket heeft minstens één emoji nodig.
packs-import-title = Emoji's importeren
packs-import-reading = Je afbeeldingen lezen…
packs-import-count = { $count } gekozen, nog { $room } plekken vrij
packs-import-fill = Vierkant vullen
packs-import-keep = Uitsnede behouden
packs-import-upload = { $count ->
    [one] { $count } emoji uploaden
   *[other] { $count } emoji's uploaden
}
packs-import-over = { $over ->
    [one] { $over } emoji te veel voor dit pakket.
   *[other] { $over } emoji's te veel voor dit pakket.
}
packs-import-trim = Overtollige weglaten
packs-import-skipped = { $count ->
    [one] { $count } bestand overgeslagen dat geen afbeelding is.
   *[other] { $count } bestanden overgeslagen die geen afbeelding zijn.
}
packs-import-cut = Alleen de eerste { $max } afbeeldingen zijn toegevoegd.
packs-import-bad-zip = Een zipbestand is te groot of kan niet worden geopend.
packs-import-empty = Geen afbeeldingen gevonden.
packs-import-hint = Kies een emoji om de naam te wijzigen of hem bij te snijden.
packs-import-crop = Bijsnijden
packs-import-uncrop = Bijsnijden ongedaan maken
packs-import-remove = Verwijderen
packs-import-renamed = Die naam bestond al, dus er staat nu een nummer achter.
packs-import-wide = Deze is erg breed of hoog en kan er dus klein uitzien.
packs-import-duplicate = Twee emoji's kunnen niet dezelfde naam hebben.
packs-import-unreadable = Kan deze afbeelding niet lezen.
packs-import-too-large = Deze afbeelding is te groot om te gebruiken.
packs-import-too-long = Deze animatie heeft te veel beelden.
packs-import-too-big = Ook na verkleinen nog groter dan 256 KB. Probeer hem bij te snijden.
packs-import-left-out = { $count ->
    [one] { $count } afbeelding is niet te gebruiken en wordt weggelaten.
   *[other] { $count } afbeeldingen zijn niet te gebruiken en worden weggelaten.
}
packs-retry = { $count ->
    [one] { $count } upload opnieuw proberen
   *[other] { $count } uploads opnieuw proberen
}
packs-upload-partial = { $failed } van de { $total } emoji's zijn niet geüpload. De rest is hier bewaard. Probeer het opnieuw om het pakket af te maken.
