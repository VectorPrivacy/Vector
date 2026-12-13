### sv: machine-drafted, awaiting review by native speakers.

day-today = Idag

day-yesterday = Igår

typing-dm = Skriver...

typing-group = { $count ->
    [1] { $first } skriver...
    [2] { $first } och { $second } skriver...
    [3] { $first }, { $second } och { $third } skriver...
   *[other] Flera personer skriver...
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> skriver
    [2] <b>{ $first }</b> och <b>{ $second }</b> skriver
    [3] <b>{ $first }</b>, <b>{ $second }</b> och <b>{ $third }</b> skriver
   *[other] Flera personer skriver
}

hidden-blocked = Blockerat meddelande

hidden-unauthorized = Obehörig avsändare

hidden-no-send = Postat där personen inte kan skicka

hidden-timed-out = Skickat under timeout

hidden-blocked-run = { $count ->
    [one] { $count } blockerat meddelande
   *[other] { $count } blockerade meddelanden
}

hidden-hide = { $what } · Dölj

system-left = <b>{ $name }</b> har lämnat

system-joined = <b>{ $name }</b> har gått med

system-joined-via = <b>{ $name }</b> har gått med via { $link }

system-removed = <b>{ $name }</b> togs bort

system-wallpaper-changed = { $count ->
    [one] <b>{ $name }</b> bytte bakgrundsbild
   *[other] <b>{ $name }</b> bytte bakgrundsbild { $count } gånger
}

system-wallpaper-removed = { $count ->
    [one] <b>{ $name }</b> tog bort bakgrundsbilden
   *[other] <b>{ $name }</b> tog bort bakgrundsbilden { $count } gånger
}

system-pins-modified = { $count ->
    [one] <b>{ $name }</b> ändrade de fästa meddelandena
   *[other] <b>{ $name }</b> ändrade de fästa meddelandena { $count } gånger
}

system-timer-set = <b>{ $name }</b> ställde in självförstörelsetimern på { $duration }

system-timer-off = <b>{ $name }</b> stängde av självförstörelsetimern

system-via-tip = { $name }s inbjudningslänk

compose-lock-blocked = Avblockera för att skicka meddelanden

compose-lock-dissolved = Den här communityn har upplösts.

compose-lock-no-permission = Du kan inte skicka meddelanden i den här kanalen

compose-lock-key-pending = Din nyckel för att posta här är på väg

compose-lock-timed-out = Du har timeout till { $until }

chat-end-blocked = Blockerad: du får inga nya meddelanden från personen

chat-end-dissolved = Den här communityn upplöstes av ägaren.

chat-end-dissolved-named = { $name } upplöstes av ägaren.

wallpaper-remove-title = Ta bort bakgrundsbild?

wallpaper-remove-text = Detta tar bort bakgrundsbilden och återgår till standardtemat. Ändringen synkas till din kontakt och dina andra enheter.

wallpaper-uploading = Laddar upp…

wallpaper-uploading-percent = Laddar upp… { $percent } %

block-user-title = Blockera användare

block-user-text = Är du säker på att du vill blockera den här användaren? Du får inga fler DM från hen.

chat-notify-failed = Aviseringsinställningar

chat-mute-failed = Tysta

unread-jump-syncing = Synkar…

unread-jump-syncing-percent = Synkar… { $percent } %

unread-jump-unreachable = Det gick inte att nå det första olästa meddelandet.

emoji-unavailable-title = Emojin är inte tillgänglig

emoji-unavailable-text = Den här emojin kunde inte läsas in (värden kan vara offline, eller så har filen tagits bort).

emoji-unavailable-why = Den här emojin kunde inte läsas in ({ $why }).

block-user-done = Användaren blockerad

unblock-user-done = Användaren avblockerad

unblock-user-title = Avblockera användare

unblock-user-text = Är du säker på att du vill avblockera { $name }?

request-accept-failed = Det gick inte att acceptera

wallpaper-remove-failed = Bakgrundsbilden togs inte bort

wallpaper-processing = Bearbetar bild...

wallpaper-bad-image = Den bilden kunde inte användas

wallpaper-edit-mode = Redigeringsläge är aktiverat.

wallpaper-static-title = Bara statiska bakgrundsbilder

wallpaper-static-text = Vectors bakgrundsbilder animeras inte. Vi tog den första bildrutan från din bild och använde den i stället.

wallpaper-hidden-title = Bakgrundsbild

wallpaper-hidden-text = Din bakgrundsbild är inställd. Om du vill kunna se den, aktivera <b>Inställningar → Visning → Bakgrundsbild</b>.

wallpaper-not-sent = Bakgrundsbilden skickades inte

chat-notes = Anteckningar

chat-notes-subtitle = Krypterade anteckningar till dig själv

chat-call = Ring

chat-options = Chattalternativ

chat-menu-self-destruct = Självförstörelsetimer

chat-menu-auto-translate = Översätt automatiskt

chat-menu-edit-channel = Redigera kanal

chat-menu-wallpaper-change = Byt bakgrundsbild

chat-menu-wallpaper-remove = Ta bort bakgrundsbild

self-destruct-permanent = Permanent

self-destruct-channel = Kanalens timer ({ $duration })

self-destruct-years = { $count ->
    [one] { $count } år
   *[other] { $count } år
}

self-destruct-weeks = { $count ->
    [one] { $count } vecka
   *[other] { $count } veckor
}

self-destruct-days = { $count ->
    [one] { $count } dag
   *[other] { $count } dagar
}

self-destruct-hours = { $count ->
    [one] { $count } timme
   *[other] { $count } timmar
}

self-destruct-minutes = { $count ->
    [one] { $count } minut
   *[other] { $count } minuter
}

self-destruct-seconds = { $count ->
    [one] { $count } sekund
   *[other] { $count } sekunder
}

chat-timeline = Meddelanden

day-divider = <b>{ $day }</b>, { $time }

history-loading = Läser in äldre meddelanden…

history-failed = Det gick inte att läsa in äldre meddelanden

history-retry = Försök igen

chat-unread-divider = Nytt

chat-start-channel-title = Välkommen till #{ $name }

chat-start-channel = Detta är början på kanalen.

chat-start-channel-alone = Detta är allra första början på kanalen, säg hej! 👋

chat-start-limited = Detta är början på din historik.

chat-start-notes = Detta är början på dina anteckningar.

chat-start-dm = Detta är början på din konversation.

unread-jump-lots = Mycket oläst historik: fortsätta läsa in?

unread-jump-count = { NUMBER($count) }+ nya meddelanden

request-title = Meddelandeförfrågan

request-load-pictures = Acceptera för att läsa in media och profil

request-load = Acceptera för att läsa in media

request-block = Blockera

request-accept = Acceptera

emoji-why-cancelled = Avbruten

emoji-why-not-found = Hittades inte

emoji-why-invalid = Ogiltig bild

emoji-why-too-large = Bilden är för stor

emoji-why-no-cache = Ingen cachekatalog

emoji-why-bad-url = Ogiltig emoji-URL

emoji-why-integrity = Bilden klarade inte integritetskontrollen

wallpaper-blur = Oskärpa

wallpaper-brightness = Ljusstyrka

react-by-1 = reaktion från { $a }

react-by-2 = reaktion från { $a } och { $b }

react-by-3 = reaktion från { $a }, { $b } och { $c }

react-by-more = { $count ->
    [one] reaktion från { $a }, { $b }, { $c } och { $count } till
   *[other] reaktion från { $a }, { $b }, { $c } och { $count } till
}

react-details = Högerklicka för detaljer

jump-present = Hoppa till nuet

jump-new = { $count ->
    [one] { $count } nytt meddelande
   *[other] { $count } nya meddelanden
}

jump-new-many = 99+ nya meddelanden

share-choose-chat = Välj en chatt att vidarebefordra till
