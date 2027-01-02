### af: machine-drafted, awaiting review by native speakers.

day-today = Vandag

day-yesterday = Gister

typing-dm = Tik tans...

typing-group = { $count ->
    [1] { $first } tik tans...
    [2] { $first } en { $second } tik tans...
    [3] { $first }, { $second } en { $third } tik tans...
   *[other] Verskeie mense tik tans...
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> tik tans
    [2] <b>{ $first }</b> en <b>{ $second }</b> tik tans
    [3] <b>{ $first }</b>, <b>{ $second }</b> en <b>{ $third }</b> tik tans
    [one] { $count } persoon tik tans
   *[other] { $count } mense tik tans
}
doing-recording = <b>{ $name }</b> neem ’n stemboodskap op
doing-recording-short = <b>{ $name }</b> neem op
doing-sending-file = <b>{ $name }</b> stuur ’n lêer
doing-sending-image = <b>{ $name }</b> stuur ’n prent
doing-sending-video = <b>{ $name }</b> stuur ’n video
doing-sending-audio = <b>{ $name }</b> stuur ’n oudiolêer
doing-sending-voice = <b>{ $name }</b> stuur ’n stemboodskap
doing-and-others = { $said }, { $count ->
    [one] nog { $count } tik ook
   *[other] nog { $count } tik ook
}
doing-as-yapping = <b>{ $name }</b> babbel
doing-as-scribing = <b>{ $name }</b> krabbel
doing-as-pondering = <b>{ $name }</b> peins
doing-as-waffling = <b>{ $name }</b> klets kaf
doing-as-spilling-tea = <b>{ $name }</b> skinder
doing-as-ranting = <b>{ $name }</b> raas en tier
doing-as-cooking = <b>{ $name }</b> kook iets op
doing-as-scheming = <b>{ $name }</b> broei iets uit
doing-as-strongly-debating = <b>{ $name }</b> stry hewig
doing-as-daydreaming = <b>{ $name }</b> dagdroom
doing-as-overthinking = <b>{ $name }</b> dink te veel
doing-as-typing-with-paws = <b>{ $name }</b> tik met pote
doing-words-typing = tik
doing-words-yapping = babbel
doing-words-scribing = krabbel
doing-words-pondering = peins
doing-words-waffling = klets kaf
doing-words-spilling-tea = skinder
doing-words-ranting = raas en tier
doing-words-cooking = kook iets op
doing-words-scheming = broei iets uit
doing-words-strongly-debating = stry hewig
doing-words-daydreaming = dagdroom
doing-words-overthinking = dink te veel
doing-words-typing-with-paws = tik met pote
doing-own-hint = beplan wraak
doing-preview-recording = Neem tans ’n stemboodskap op...
doing-preview-file = Stuur tans ’n lêer...
doing-preview-image = Stuur tans ’n prent...
doing-preview-video = Stuur tans ’n video...
doing-preview-audio = Stuur tans ’n oudiolêer...
doing-preview-voice = Stuur tans ’n stemboodskap...

hidden-blocked = Geblokkeerde boodskap

hidden-unauthorized = Nie gemagtig om te plaas nie

hidden-no-send = Geplaas waar hulle nie mag stuur nie

hidden-timed-out = Gestuur terwyl geskors

hidden-blocked-run = { $count ->
    [one] { $count } geblokkeerde boodskap
   *[other] { $count } geblokkeerde boodskappe
}

hidden-hide = { $what } · Versteek

system-left = <b>{ $name }</b> het verlaat

system-joined = <b>{ $name }</b> het aangesluit

system-joined-via = <b>{ $name }</b> het deur { $link } aangesluit

system-removed = <b>{ $name }</b> is verwyder

system-wallpaper-changed = { $count ->
    [one] <b>{ $name }</b> het die muurpapier verander
   *[other] <b>{ $name }</b> het die muurpapier { $count } keer verander
}

system-wallpaper-removed = { $count ->
    [one] <b>{ $name }</b> het die muurpapier verwyder
   *[other] <b>{ $name }</b> het die muurpapier { $count } keer verwyder
}

system-pins-modified = { $count ->
    [one] <b>{ $name }</b> het die vasgepende boodskappe verander
   *[other] <b>{ $name }</b> het die vasgepende boodskappe { $count } keer verander
}

system-hide-title = { $count ->
    [one] Versteek hierdie stelselboodskap?
   *[other] Versteek hierdie { $count } stelselboodskappe?
}

system-hide-text = { $count ->
    [one] Versteek hierdie stelselboodskap permanent vir almal in die gemeenskap. Dit kan nie ongedaan gemaak word nie.
   *[other] Versteek hierdie stelselboodskappe permanent vir almal in die gemeenskap. Dit kan nie ongedaan gemaak word nie.
}

system-timer-set = <b>{ $name }</b> het die selfvernietigingsklok op { $duration } gestel

system-timer-off = <b>{ $name }</b> het die selfvernietigingsklok afgeskakel

system-via-tip = { $name } se uitnodigingskakel

compose-lock-blocked = Deblokkeer om boodskappe te stuur

compose-lock-dissolved = Hierdie gemeenskap is ontbind.

compose-lock-no-permission = Jy kan nie boodskappe in hierdie kanaal stuur nie

compose-lock-key-pending = Jou sleutel om hier te plaas is op pad

compose-lock-timed-out = Jy is tot { $until } geskors

chat-end-blocked = Geblokkeer: jy sal nie nuwe boodskappe van hulle kry nie

chat-end-dissolved = Hierdie gemeenskap is deur die eienaar ontbind.

chat-end-dissolved-named = { $name } is deur die eienaar ontbind.

wallpaper-remove-title = Verwyder muurpapier?

wallpaper-remove-text = Dit verwyder die muurpapier en bring die verstektema terug. Die verandering sinkroniseer na jou kontak en jou ander toestelle.

wallpaper-uploading = Laai op…

wallpaper-uploading-percent = Laai op… { $percent }%

block-user-title = Blokkeer gebruiker

block-user-text = Is jy seker jy wil hierdie gebruiker blokkeer? Jy sal nie meer direkte boodskappe van hulle kry nie.

chat-notify-failed = Kennisgewinginstellings

chat-mute-failed = Demp

unread-jump-syncing = Sinkroniseer tans…

unread-jump-syncing-percent = Sinkroniseer tans… { $percent }%

unread-jump-unreachable = Kon nie die eerste ongeleesde boodskap bereik nie.

emoji-unavailable-title = Emoji nie beskikbaar nie

emoji-unavailable-text = Hierdie emoji kon nie laai nie (die gasheer is dalk vanlyn, of die lêer is verwyder).

emoji-unavailable-why = Hierdie emoji kon nie laai nie ({ $why }).

block-user-done = Gebruiker geblokkeer

unblock-user-done = Gebruiker gedeblokkeer

unblock-user-title = Deblokkeer gebruiker

unblock-user-text = Is jy seker jy wil { $name } deblokkeer?

request-accept-failed = Kon nie aanvaar nie

wallpaper-remove-failed = Muurpapier nie verwyder nie

wallpaper-processing = Verwerk prent...

wallpaper-bad-image = Kon nie daardie prent gebruik nie

wallpaper-edit-mode = Wysigmodus is aan.

wallpaper-static-title = Net stilstaande muurpapiere

wallpaper-static-text = Muurpapiere in Vector beweeg nie. Ons het die eerste raam van jou prent geneem om eerder te gebruik.

wallpaper-hidden-title = Agtergrondmuurpapier

wallpaper-hidden-text = Jou muurpapier is gestel. As jy dit wil sien, skakel <b>Instellings → Vertoon → Agtergrondmuurpapier</b> aan.

wallpaper-not-sent = Muurpapier nie gestuur nie

chat-notes = Notas

chat-notes-subtitle = Geënkripteerde notas aan jouself

chat-call = Bel

chat-options = Kletsopsies

chat-menu-self-destruct = Selfvernietigingsklok

chat-menu-auto-translate = Vertaal outomaties

chat-menu-edit-channel = Wysig kanaal

chat-menu-wallpaper-change = Verander muurpapier

chat-menu-wallpaper-remove = Verwyder muurpapier

self-destruct-permanent = Permanent

self-destruct-channel = Kanaal se klok ({ $duration })

self-destruct-years = { $count ->
    [one] { $count } jaar
   *[other] { $count } jaar
}

self-destruct-weeks = { $count ->
    [one] { $count } week
   *[other] { $count } weke
}

self-destruct-days = { $count ->
    [one] { $count } dag
   *[other] { $count } dae
}

self-destruct-hours = { $count ->
    [one] { $count } uur
   *[other] { $count } uur
}

self-destruct-minutes = { $count ->
    [one] { $count } minuut
   *[other] { $count } minute
}

self-destruct-seconds = { $count ->
    [one] { $count } sekonde
   *[other] { $count } sekondes
}

chat-timeline = Boodskappe

day-divider = <b>{ $day }</b>, { $time }

history-loading = Laai ouer boodskappe…

history-failed = Kon nie ouer boodskappe laai nie

history-retry = Probeer weer

chat-unread-divider = Nuut

chat-start-channel-title = Welkom by #{ $name }

chat-start-channel = Dit is die begin van die kanaal.

chat-start-channel-alone = Dit is die heel begin van die kanaal, sê hallo! 👋

chat-start-limited = Dit is die begin van jou geskiedenis.

chat-start-notes = Dit is die begin van jou notas.

chat-start-dm = Dit is die begin van julle gesprek.

unread-jump-lots = Baie ongeleesde geskiedenis: laai verder?

unread-jump-count = { NUMBER($count) }+ nuwe boodskappe

request-title = Boodskapversoek

request-load-pictures = Aanvaar om media en profiel te laai

request-load = Aanvaar om media te laai

request-block = Blokkeer

request-accept = Aanvaar

emoji-why-cancelled = Gekanselleer

emoji-why-not-found = Nie gevind nie

emoji-why-invalid = Ongeldige prent

emoji-why-too-large = Prent te groot

emoji-why-no-cache = Geen kasgids nie

emoji-why-bad-url = Ongeldige emoji-URL

emoji-why-integrity = Die prent het die integriteitstoets gedruip

wallpaper-blur = Vervaag

wallpaper-brightness = Helderheid

react-by-1 = reaksie van { $a }

react-by-2 = reaksies van { $a } en { $b }

react-by-3 = reaksies van { $a }, { $b } en { $c }

react-by-more = { $count ->
    [one] reaksies van { $a }, { $b }, { $c } en nog { $count }
   *[other] reaksies van { $a }, { $b }, { $c } en nog { $count }
}

react-details = Regsklik vir besonderhede

jump-present = Spring na die nuutste

jump-new = { $count ->
    [one] { $count } nuwe boodskap
   *[other] { $count } nuwe boodskappe
}

jump-new-many = 99+ nuwe boodskappe

share-choose-chat = Kies ’n klets om na aan te stuur

self-destruct-share-failed = Selfvernietigingsklok nie verander nie
self-destruct-unshared = { $name } se nuutste boodskap is nie gestel om te verdwyn nie. Hul app deel dalk nog nie die klok nie.
