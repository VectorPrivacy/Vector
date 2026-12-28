### nl: machine-drafted, awaiting review by native speakers.

## Date dividers in the message timeline

day-today = Vandaag
day-yesterday = Gisteren

## Typing

typing-dm = Aan het typen...

typing-group = { $count ->
    [1] { $first } is aan het typen...
    [2] { $first } en { $second } zijn aan het typen...
    [3] { $first }, { $second } en { $third } zijn aan het typen...
   *[other] Meerdere mensen zijn aan het typen...
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> is aan het typen
    [2] <b>{ $first }</b> en <b>{ $second }</b> zijn aan het typen
    [3] <b>{ $first }</b>, <b>{ $second }</b> en <b>{ $third }</b> zijn aan het typen
   *[other] { $count } mensen zijn aan het typen
}
doing-recording = <b>{ $name }</b> neemt een spraakbericht op
doing-recording-short = <b>{ $name }</b> neemt op
doing-sending-file = <b>{ $name }</b> stuurt een bestand
doing-sending-image = <b>{ $name }</b> stuurt een foto
doing-sending-video = <b>{ $name }</b> stuurt een video
doing-sending-audio = <b>{ $name }</b> stuurt een audiobestand
doing-sending-voice = <b>{ $name }</b> stuurt een spraakbericht
doing-and-others = { $said }, { $count ->
    [one] nog { $count } persoon typt
   *[other] nog { $count } anderen typen
}
doing-as-yapping = <b>{ $name }</b> ratelt door
doing-as-scribing = <b>{ $name }</b> zit te pennen
doing-as-pondering = <b>{ $name }</b> peinst
doing-as-waffling = <b>{ $name }</b> zwamt
doing-as-spilling-tea = <b>{ $name }</b> roddelt
doing-as-ranting = <b>{ $name }</b> foetert
doing-as-cooking = <b>{ $name }</b> broedt iets uit
doing-as-scheming = <b>{ $name }</b> smeedt plannen
doing-as-strongly-debating = <b>{ $name }</b> bekvecht
doing-as-daydreaming = <b>{ $name }</b> dagdroomt
doing-as-overthinking = <b>{ $name }</b> piekert
doing-as-typing-with-paws = <b>{ $name }</b> typt met pootjes
doing-words-typing = typt
doing-words-yapping = ratelt door
doing-words-scribing = zit te pennen
doing-words-pondering = peinst
doing-words-waffling = zwamt
doing-words-spilling-tea = roddelt
doing-words-ranting = foetert
doing-words-cooking = broedt iets uit
doing-words-scheming = smeedt plannen
doing-words-strongly-debating = bekvecht
doing-words-daydreaming = dagdroomt
doing-words-overthinking = piekert
doing-words-typing-with-paws = typt met pootjes
doing-own-hint = beraamt wraak
doing-preview-recording = Neemt een spraakbericht op...
doing-preview-file = Stuurt een bestand...
doing-preview-image = Stuurt een foto...
doing-preview-video = Stuurt een video...
doing-preview-audio = Stuurt een audiobestand...
doing-preview-voice = Stuurt een spraakbericht...

## Messages shown collapsed, on the button that reveals them

hidden-blocked = Geblokkeerd bericht
hidden-unauthorized = Geen recht om te plaatsen
hidden-no-send = Geplaatst zonder toestemming
hidden-timed-out = Verstuurd tijdens een time-out
hidden-blocked-run = { $count ->
    [one] { $count } geblokkeerd bericht
   *[other] { $count } geblokkeerde berichten
}
hidden-hide = { $what } · Verbergen

## Membership and chat events, as lines in the timeline

system-left = <b>{ $name }</b> is vertrokken
system-joined = <b>{ $name }</b> is erbij gekomen
system-joined-via = <b>{ $name }</b> is erbij gekomen via { $link }
system-removed = <b>{ $name }</b> is verwijderd
system-wallpaper-changed = { $count ->
    [one] <b>{ $name }</b> heeft de achtergrond gewijzigd
   *[other] <b>{ $name }</b> heeft de achtergrond { $count } keer gewijzigd
}
system-wallpaper-removed = { $count ->
    [one] <b>{ $name }</b> heeft de achtergrond verwijderd
   *[other] <b>{ $name }</b> heeft de achtergrond { $count } keer verwijderd
}
system-pins-modified = { $count ->
    [one] <b>{ $name }</b> heeft de vastgezette berichten gewijzigd
   *[other] <b>{ $name }</b> heeft de vastgezette berichten { $count } keer gewijzigd
}
system-hide-title = { $count ->
    [one] Dit systeembericht verbergen?
   *[other] Deze { $count } systeemberichten verbergen?
}
system-hide-text = { $count ->
    [one] Dit systeembericht wordt voorgoed verborgen voor iedereen in de community. Dat kun je niet ongedaan maken.
   *[other] Deze systeemberichten worden voorgoed verborgen voor iedereen in de community. Dat kun je niet ongedaan maken.
}
system-timer-set = <b>{ $name }</b> heeft de zelfvernietigingstimer ingesteld op { $duration }
system-timer-off = <b>{ $name }</b> heeft de zelfvernietigingstimer uitgezet
system-via-tip = Uitnodigingslink van { $name }

## Why the composer can't send, shown as its placeholder

compose-lock-blocked = Deblokkeer om berichten te versturen
compose-lock-dissolved = Deze community is opgeheven.
compose-lock-no-permission = Je kunt geen berichten versturen in dit kanaal
compose-lock-key-pending = De sleutel om hier berichten te plaatsen is onderweg
compose-lock-timed-out = Je hebt een time-out tot { $until }

## What closes the timeline

chat-end-blocked = Geblokkeerd: je ontvangt geen nieuwe berichten meer van deze persoon
chat-end-dissolved = Deze community is opgeheven door de eigenaar.
chat-end-dissolved-named = { $name } is opgeheven door de eigenaar.

## A chat's wallpaper

wallpaper-remove-title = Achtergrond verwijderen?
wallpaper-remove-text = De achtergrond verdwijnt en je ziet weer het standaardthema. Dat geldt ook voor je contact en op je andere apparaten.
wallpaper-uploading = Uploaden…
wallpaper-uploading-percent = Uploaden… { $percent }%

## Blocking someone from a chat

block-user-title = Gebruiker blokkeren
block-user-text = Weet je zeker dat je deze gebruiker wilt blokkeren? Je ontvangt dan geen privéberichten meer van deze persoon.

## Titles of the popup when a notification setting couldn't be saved

chat-notify-failed = Meldingsinstellingen
chat-mute-failed = Dempen

## Jumping to the first unread message

unread-jump-syncing = Synchroniseren…
unread-jump-syncing-percent = Synchroniseren… { $percent }%
unread-jump-unreachable = Kan het eerste ongelezen bericht niet vinden.

## A custom emoji that didn't load, on clicking it

emoji-unavailable-title = Emoji niet beschikbaar
emoji-unavailable-text = Deze emoji kan niet worden geladen (misschien is de server offline of is het bestand verwijderd).
emoji-unavailable-why = Deze emoji kan niet worden geladen ({ $why }).

## Blocking and unblocking: the toast once it's done

block-user-done = Gebruiker geblokkeerd
unblock-user-done = Gebruiker gedeblokkeerd
unblock-user-title = Gebruiker deblokkeren
unblock-user-text = Weet je zeker dat je { $name } wilt deblokkeren?
request-accept-failed = Accepteren mislukt
wallpaper-remove-failed = Achtergrond niet verwijderd
self-destruct-share-failed = Zelfvernietigingstimer niet gewijzigd
self-destruct-unshared = Het nieuwste bericht van { $name } is niet ingesteld om te verdwijnen. Misschien deelt de app van { $name } de timer nog niet.
wallpaper-processing = Afbeelding verwerken...
wallpaper-bad-image = Kan die afbeelding niet gebruiken
wallpaper-edit-mode = De bewerkmodus staat aan.
wallpaper-static-title = Alleen stilstaande achtergronden
wallpaper-static-text = Achtergronden in Vector bewegen niet. We hebben het eerste beeld van je afbeelding gebruikt.
wallpaper-hidden-title = Achtergrond
wallpaper-hidden-text = Je achtergrond is ingesteld. Wil je hem zien? Zet dan <b>Instellingen → Weergave → Achtergrond</b> aan.
wallpaper-not-sent = Achtergrond niet verstuurd

## A chat's header

chat-notes = Notities
chat-notes-subtitle = Versleutelde notities voor jezelf
chat-call = Bellen
chat-options = Chatopties
chat-menu-self-destruct = Zelfvernietigingstimer
chat-menu-auto-translate = Automatisch vertalen
chat-menu-edit-channel = Kanaal bewerken
chat-menu-wallpaper-change = Achtergrond wijzigen
chat-menu-wallpaper-remove = Achtergrond verwijderen

## How long new messages last, in the Self-Destruct Timer menu

self-destruct-permanent = Permanent
self-destruct-channel = Kanaaltimer ({ $duration })
self-destruct-years = { $count ->
    [one] { $count } jaar
   *[other] { $count } jaar
}
self-destruct-weeks = { $count ->
    [one] { $count } week
   *[other] { $count } weken
}
self-destruct-days = { $count ->
    [one] { $count } dag
   *[other] { $count } dagen
}
self-destruct-hours = { $count ->
    [one] { $count } uur
   *[other] { $count } uur
}
self-destruct-minutes = { $count ->
    [one] { $count } minuut
   *[other] { $count } minuten
}
self-destruct-seconds = { $count ->
    [one] { $count } seconde
   *[other] { $count } seconden
}

## The timeline

chat-timeline = Berichten
day-divider = <b>{ $day }</b>, { $time }
history-loading = Oudere berichten laden…
history-failed = Oudere berichten laden mislukt
history-retry = Opnieuw proberen
chat-unread-divider = Nieuw
chat-start-channel-title = Welkom bij #{ $name }
chat-start-channel = Dit is het begin van het kanaal.
chat-start-channel-alone = Dit is het allereerste begin van het kanaal, zeg eens hallo! 👋
chat-start-limited = Dit is het begin van je geschiedenis.
chat-start-notes = Dit is het begin van je notities.
chat-start-dm = Dit is het begin van je gesprek.
unread-jump-lots = Er is nog veel ongelezen. Verder laden?
unread-jump-count = { NUMBER($count) }+ nieuwe berichten

## A message request, above the composer

request-title = Berichtverzoek
request-load-pictures = Accepteer om media en het profiel te laden
request-load = Accepteer om media te laden
request-block = Blokkeren
request-accept = Accepteren
emoji-why-cancelled = Geannuleerd
emoji-why-not-found = Niet gevonden
emoji-why-invalid = Ongeldige afbeelding
emoji-why-too-large = Afbeelding te groot
emoji-why-no-cache = Geen cachemap
emoji-why-bad-url = Ongeldige emoji-URL
emoji-why-integrity = De afbeelding is beschadigd of gewijzigd
wallpaper-blur = Vervaging
wallpaper-brightness = Helderheid

## Who reacted, on hovering a reaction

react-by-1 = reactie van { $a }
react-by-2 = reactie van { $a } en { $b }
react-by-3 = reactie van { $a }, { $b } en { $c }
react-by-more = { $count ->
    [one] reactie van { $a }, { $b }, { $c } en nog { $count } ander
   *[other] reactie van { $a }, { $b }, { $c } en nog { $count } anderen
}
react-details = Klik met de rechtermuisknop voor details

## The button back to the newest message

jump-present = Naar het nieuwste bericht
jump-new = { $count ->
    [one] { $count } nieuw bericht
   *[other] { $count } nieuwe berichten
}
jump-new-many = 99+ nieuwe berichten
share-choose-chat = Kies een chat om naar door te sturen
