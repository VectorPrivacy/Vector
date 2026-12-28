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
   *[other] { $count } personer skriver
}
doing-recording = <b>{ $name }</b> spelar in ett röstmeddelande
doing-recording-short = <b>{ $name }</b> spelar in
doing-sending-file = <b>{ $name }</b> skickar en fil
doing-sending-image = <b>{ $name }</b> skickar en bild
doing-sending-video = <b>{ $name }</b> skickar en video
doing-sending-audio = <b>{ $name }</b> skickar en ljudfil
doing-sending-voice = <b>{ $name }</b> skickar ett röstmeddelande
doing-and-others = { $said }, { $count ->
    [one] { $count } till skriver
   *[other] { $count } till skriver
}
doing-as-yapping = <b>{ $name }</b> babblar
doing-as-scribing = <b>{ $name }</b> präntar
doing-as-pondering = <b>{ $name }</b> grunnar
doing-as-waffling = <b>{ $name }</b> svamlar
doing-as-spilling-tea = <b>{ $name }</b> skvallrar
doing-as-ranting = <b>{ $name }</b> gormar
doing-as-cooking = <b>{ $name }</b> kokar ihop nåt
doing-as-scheming = <b>{ $name }</b> smider planer
doing-as-strongly-debating = <b>{ $name }</b> käbblar
doing-as-daydreaming = <b>{ $name }</b> dagdrömmer
doing-as-overthinking = <b>{ $name }</b> övertänker
doing-as-typing-with-paws = <b>{ $name }</b> skriver med tassar
doing-words-typing = skriver
doing-words-yapping = babblar
doing-words-scribing = präntar
doing-words-pondering = grunnar
doing-words-waffling = svamlar
doing-words-spilling-tea = skvallrar
doing-words-ranting = gormar
doing-words-cooking = kokar ihop nåt
doing-words-scheming = smider planer
doing-words-strongly-debating = käbblar
doing-words-daydreaming = dagdrömmer
doing-words-overthinking = övertänker
doing-words-typing-with-paws = skriver med tassar
doing-own-hint = planerar hämnd
doing-preview-recording = Spelar in ett röstmeddelande...
doing-preview-file = Skickar en fil...
doing-preview-image = Skickar en bild...
doing-preview-video = Skickar en video...
doing-preview-audio = Skickar en ljudfil...
doing-preview-voice = Skickar ett röstmeddelande...

hidden-blocked = Blockerat meddelande

hidden-unauthorized = Avsändaren får inte skriva här

hidden-no-send = Skrivet där personen inte får skriva

hidden-timed-out = Skickat under en timeout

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
system-hide-title = { $count ->
    [one] Dölja systemmeddelandet?
   *[other] Dölja de här { $count } systemmeddelandena?
}
system-hide-text = { $count ->
    [one] Systemmeddelandet döljs för gott för alla i communityn. Det går inte att ångra.
   *[other] Systemmeddelandena döljs för gott för alla i communityn. Det går inte att ångra.
}

system-timer-set = <b>{ $name }</b> satte självförstörelsetimern på { $duration }

system-timer-off = <b>{ $name }</b> stängde av självförstörelsetimern

system-via-tip = Inbjudningslänk från { $name }

compose-lock-blocked = Sluta blockera för att skicka meddelanden

compose-lock-dissolved = Communityn är upplöst.

compose-lock-no-permission = Du kan inte skicka meddelanden i den här kanalen

compose-lock-key-pending = Nyckeln du behöver för att skriva här är på väg

compose-lock-timed-out = Du har timeout till { $until }

chat-end-blocked = Blockerad: du får inga nya meddelanden från personen

chat-end-dissolved = Ägaren har upplöst den här communityn.

chat-end-dissolved-named = Ägaren har upplöst { $name }.

wallpaper-remove-title = Ta bort bakgrundsbilden?

wallpaper-remove-text = Bakgrundsbilden tas bort och standardtemat visas igen. Ändringen synkas till din kontakt och dina andra enheter.

wallpaper-uploading = Laddar upp…

wallpaper-uploading-percent = Laddar upp… { $percent } %

block-user-title = Blockera användare

block-user-text = Vill du blockera den här användaren? Du får inga fler DM från personen.

chat-notify-failed = Aviseringsinställningar

chat-mute-failed = Tysta

unread-jump-syncing = Synkar…

unread-jump-syncing-percent = Synkar… { $percent } %

unread-jump-unreachable = Det gick inte att hoppa till det första olästa meddelandet.

emoji-unavailable-title = Emojin går inte att visa

emoji-unavailable-text = Emojin kunde inte laddas (servern kan vara nere, eller så har filen tagits bort).

emoji-unavailable-why = Emojin kunde inte laddas ({ $why }).

block-user-done = Användaren är blockerad

unblock-user-done = Användaren är inte längre blockerad

unblock-user-title = Sluta blockera

unblock-user-text = Vill du sluta blockera { $name }?

request-accept-failed = Det gick inte att acceptera

wallpaper-remove-failed = Bakgrundsbilden togs inte bort
self-destruct-share-failed = Självförstörelsetimern ändrades inte
self-destruct-unshared = Det senaste meddelandet från { $name } försvinner inte. Personens app kanske inte har fått timern än.

wallpaper-processing = Bearbetar bild...

wallpaper-bad-image = Den bilden går inte att använda

wallpaper-edit-mode = Redigeringsläget är på.

wallpaper-static-title = Bara stillbilder som bakgrund

wallpaper-static-text = Bakgrundsbilder i Vector rör sig inte. Vi använde den första rutan i din bild i stället.

wallpaper-hidden-title = Bakgrundsbild

wallpaper-hidden-text = Bakgrundsbilden är inställd. Slå på <b>Inställningar → Visning → Bakgrundsbild</b> om du vill se den.

wallpaper-not-sent = Bakgrundsbilden skickades inte

chat-notes = Anteckningar

chat-notes-subtitle = Krypterade anteckningar till dig själv

chat-call = Ring

chat-options = Chattalternativ

chat-menu-self-destruct = Självförstörelsetimer

chat-menu-auto-translate = Översätt automatiskt

chat-menu-edit-channel = Redigera kanal

chat-menu-wallpaper-change = Byt bakgrundsbild

chat-menu-wallpaper-remove = Ta bort bakgrundsbilden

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

history-loading = Laddar äldre meddelanden…

history-failed = Det gick inte att ladda äldre meddelanden

history-retry = Försök igen

chat-unread-divider = Nytt

chat-start-channel-title = Välkommen till #{ $name }

chat-start-channel = Här börjar kanalen.

chat-start-channel-alone = Här börjar kanalen. Säg hej! 👋

chat-start-limited = Här börjar din historik.

chat-start-notes = Här börjar dina anteckningar.

chat-start-dm = Här börjar er konversation.

unread-jump-lots = Det finns mycket oläst: fortsätta ladda?

unread-jump-count = { NUMBER($count) }+ nya meddelanden

request-title = Meddelandeförfrågan

request-load-pictures = Acceptera för att visa media och profil

request-load = Acceptera för att visa media

request-block = Blockera

request-accept = Acceptera

emoji-why-cancelled = Avbrutet

emoji-why-not-found = Hittades inte

emoji-why-invalid = Ogiltig bild

emoji-why-too-large = Bilden är för stor

emoji-why-no-cache = Cachemapp saknas

emoji-why-bad-url = Ogiltig webbadress till emojin

emoji-why-integrity = Bilden är skadad eller ändrad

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

jump-present = Hoppa till det senaste

jump-new = { $count ->
    [one] { $count } nytt meddelande
   *[other] { $count } nya meddelanden
}

jump-new-many = 99+ nya meddelanden

share-choose-chat = Välj en chatt att vidarebefordra till
