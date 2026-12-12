### nl: machine-drafted, awaiting review by native speakers.

## A pack's menu in the emoji picker

packs-share = Pakket delen
packs-edit = Pakket bewerken
packs-remove = Pakket verwijderen

## An emoji's menu while making a pack

packs-emoji-rename = Emoji hernoemen
packs-emoji-delete = Emoji verwijderen

## Adding and removing packs

packs-remove-failed = Kon pakket niet verwijderen
packs-add-failed = Kon pakket niet toevoegen
packs-equipped = Pakket in gebruik
packs-full-title = Pakketplaatsen vol!
packs-full-text = Vector ondersteunt maximaal { $max } pakketten in gebruik. Verwijder er een om een ander toe te voegen.
packs-full-hint = Verwijder eerst een pakket.

## Making or editing a pack.

packs-name-placeholder = Pakketnaam
packs-save = Pakket opslaan
packs-upload = Emoji uploaden
packs-upload-full = Maximum van { $max } bereikt
packs-icon-gone = Dit pakketpictogram is niet meer beschikbaar (het is mogelijk verwijderd).
packs-emoji-gone = Deze emoji is niet meer beschikbaar (hij is mogelijk verwijderd).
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
packs-shortcode-used = :{ $shortcode }: wordt al gebruikt in dit pakket.
packs-shortcode-taken = Oeps! Naam al in gebruik!
packs-shortcode-taken-text = :{ $shortcode }: wordt al gebruikt door een andere emoji in dit pakket. Kies een andere naam.
packs-shortcode-taken-title = Dubbele shortcode.

## Adding images

packs-crop-failed = Oeps! Bijsnijden mislukt!
packs-too-big = Oeps! Bestand te groot!
packs-too-big-text = Deze afbeelding kon niet onder 256 KB worden gebracht. Probeer een kleinere of eenvoudigere.
packs-crop-too-big = Oeps! Te groot na bijsnijden!
packs-crop-too-big-text = Bijsnijden tot een vierkant maakte de afbeelding groter dan de limiet van 256 KB. Probeer een versie die al vierkant is, of verklein hem iets voor het toevoegen.
packs-crop-too-big-title = Bijsnijden maakte het te groot.
packs-bad-format = Oeps! Formaat niet ondersteund!
packs-bad-format-text = Gebruik PNG, JPG, GIF of WebP.
packs-unreadable = Oeps! Kon dat niet lezen!
packs-unreadable-text = { $count ->
    [one] Die afbeelding kon niet worden geïmporteerd. Probeer PNG, JPG, GIF of WebP.
   *[other] { $count } afbeeldingen konden niet worden geïmporteerd. Probeer PNG, JPG, GIF of WebP.
}
packs-unreadable-title = Afbeelding niet ondersteund.

## An emoji that can't be used any more

packs-emoji-large = Oeps! Emoji te groot!
packs-emoji-large-text = Deze emoji is groter dan de limiet van 1 MB en kan dus niet worden gebruikt. Comprimeer hem onder 1 MB, verwijder deze en upload de kleinere versie.
packs-emoji-large-title = Comprimeren en opnieuw uploaden.
packs-emoji-unavailable = Oeps! Emoji niet beschikbaar!
packs-emoji-unavailable-text = Deze emoji is verwijderd door de host. Opnieuw uploaden lost het op: verwijder deze emoji en upload hem opnieuw.
packs-emoji-unavailable-title = Verwijderen en opnieuw uploaden.

## Saving

packs-need-emoji = Oeps! Voeg eerst een emoji toe!
packs-need-emoji-text = Een pakket heeft minstens één emoji nodig. Voeg er een toe om op te slaan, of verwijder het om het concept weg te gooien.
packs-need-name = Oeps! Geef je pakket eerst een naam!
packs-need-name-text = Geef het een naam om op te slaan, of verwijder het om het concept weg te gooien.
packs-need-shortcodes = Oeps! Je emoji's hebben namen nodig!
packs-need-shortcodes-text = Geef elke emoji een naam en sla dan op.
packs-save-failed = Kon pakket niet opslaan
packs-save-failed-text = Je emoji's zijn veilig, er is niets verloren gegaan. Een upload is niet afgerond (meestal een tijdelijke netwerkstoring). Tik op Klaar om het opnieuw te proberen.
packs-save-failed-title = Je voortgang is veilig.

## Discarding or deleting a pack

packs-discard-title = Dit pakket weggooien?
packs-discard-text = Dit pakket is nooit opgeslagen. De emoji's die je hebt toegevoegd gaan verloren.
packs-delete-title = Dit pakket verwijderen?
packs-delete-text = Hiermee worden de emojibestanden definitief van je mediaservers verwijderd en het pakket van Nostr. Dit kan niet ongedaan worden gemaakt.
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

packs-image-unreadable = Afbeelding kon niet worden gelezen (niet-ondersteund of beschadigd bestand)
packs-file-too-large = Bestand is { $size } KB, maximum is { $max } KB.
packs-file-empty = Bestand is leeg.
packs-no-media-servers = Geen Blossom-servers ingesteld.
packs-needs-emoji = Een pakket heeft minstens één emoji nodig.
