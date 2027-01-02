## Separadors de data

day-today = Avui
day-yesterday = Ahir

## Escrivint

typing-dm = Escrivint...

typing-group = { $count ->
    [1] { $first } està escrivint...
    [2] { $first } i { $second } estan escrivint...
    [3] { $first }, { $second } i { $third } estan escrivint...
   *[other] Hi ha diverses persones escrivint...
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> està escrivint
    [2] <b>{ $first }</b> i <b>{ $second }</b> estan escrivint
    [3] <b>{ $first }</b>, <b>{ $second }</b> i <b>{ $third }</b> estan escrivint
   *[other] Hi ha { $count } persones escrivint
}
doing-recording = <b>{ $name }</b> està enregistrant un missatge de veu
doing-recording-short = <b>{ $name }</b> està enregistrant
doing-sending-file = <b>{ $name }</b> està enviant un fitxer
doing-sending-image = <b>{ $name }</b> està enviant una imatge
doing-sending-video = <b>{ $name }</b> està enviant un vídeo
doing-sending-audio = <b>{ $name }</b> està enviant un fitxer d’àudio
doing-sending-voice = <b>{ $name }</b> està enviant un missatge de veu
doing-and-others = { $said }; { $count ->
    [one] { $count } persona més escrivint
   *[other] { $count } persones més escrivint
}
doing-as-yapping = <b>{ $name }</b> no calla
doing-as-scribing = <b>{ $name }</b> està gargotejant
doing-as-pondering = <b>{ $name }</b> està rumiant
doing-as-waffling = <b>{ $name }</b> s’enrotlla
doing-as-spilling-tea = <b>{ $name }</b> fa safareig
doing-as-ranting = <b>{ $name }</b> està rondinant
doing-as-cooking = <b>{ $name }</b> està cuinant
doing-as-scheming = <b>{ $name }</b> en trama alguna
doing-as-strongly-debating = <b>{ $name }</b> discuteix a mort
doing-as-daydreaming = <b>{ $name }</b> és als núvols
doing-as-overthinking = <b>{ $name }</b> li dona mil voltes
doing-as-typing-with-paws = <b>{ $name }</b> tecleja amb potes
doing-words-typing = escrivint
doing-words-yapping = sense callar
doing-words-scribing = gargotejant
doing-words-pondering = rumiant
doing-words-waffling = enrotllant-se
doing-words-spilling-tea = fent safareig
doing-words-ranting = rondinant
doing-words-cooking = cuinant
doing-words-scheming = tramant-ne alguna
doing-words-strongly-debating = discutint a mort
doing-words-daydreaming = als núvols
doing-words-overthinking = donant-hi mil voltes
doing-words-typing-with-paws = teclejant amb potes
doing-own-hint = planejant la venjança
doing-preview-recording = Enregistrant un missatge de veu...
doing-preview-file = Enviant un fitxer...
doing-preview-image = Enviant una imatge...
doing-preview-video = Enviant un vídeo...
doing-preview-audio = Enviant un fitxer d’àudio...
doing-preview-voice = Enviant un missatge de veu...

## Missatges plegats

hidden-blocked = Missatge bloquejat
hidden-unauthorized = Remitent no autoritzat
hidden-no-send = Publicat on no té permís per escriure
hidden-timed-out = Enviat durant un aïllament temporal
hidden-blocked-run = { $count ->
    [one] { $count } missatge bloquejat
   *[other] { $count } missatges bloquejats
}
hidden-hide = { $what } · Amaga

## Esdeveniments de membres i xats

system-left = <b>{ $name }</b> ha marxat
system-joined = <b>{ $name }</b> s’hi ha unit
system-joined-via = <b>{ $name }</b> s’hi ha unit amb { $link }
system-removed = S’ha expulsat <b>{ $name }</b>
system-wallpaper-changed = { $count ->
    [one] <b>{ $name }</b> ha canviat el fons de pantalla
   *[other] <b>{ $name }</b> ha canviat el fons de pantalla { $count } vegades
}
system-wallpaper-removed = { $count ->
    [one] <b>{ $name }</b> ha tret el fons de pantalla
   *[other] <b>{ $name }</b> ha tret el fons de pantalla { $count } vegades
}
system-pins-modified = { $count ->
    [one] <b>{ $name }</b> ha modificat els missatges fixats
   *[other] <b>{ $name }</b> ha modificat els missatges fixats { $count } vegades
}
system-hide-title = { $count ->
    [one] Vols amagar aquest missatge del sistema?
   *[other] Vols amagar aquests { $count } missatges del sistema?
}
system-hide-text = { $count ->
    [one] Amaga per sempre aquest missatge del sistema a tota la comunitat. No es pot desfer.
   *[other] Amaga per sempre aquests missatges del sistema a tota la comunitat. No es pot desfer.
}
system-via-tip = Enllaç d’invitació de { $name }

## Per què no es pot enviar

compose-lock-blocked = Desbloqueja per enviar missatges
compose-lock-dissolved = Aquesta comunitat s’ha dissolt.
compose-lock-no-permission = No pots enviar missatges en aquest canal
compose-lock-key-pending = La clau per publicar aquí està en camí
compose-lock-timed-out = Estàs aïllat temporalment fins a { $until }

## El final de la conversa

chat-end-blocked = Bloquejat: no rebràs missatges nous d’aquesta persona
chat-end-dissolved = El propietari ha dissolt aquesta comunitat.
chat-end-dissolved-named = El propietari ha dissolt { $name }.

## Fons de pantalla d’un xat

wallpaper-remove-title = Treure el fons de pantalla?
wallpaper-remove-text = Es traurà el fons de pantalla i es tornarà al tema per defecte. Aquest canvi se sincronitza amb el teu contacte i els teus altres dispositius.
wallpaper-uploading = Pujant…
wallpaper-uploading-percent = Pujant… { $percent }%

## Bloquejar algú

block-user-title = Bloqueja l’usuari
block-user-text = Segur que vols bloquejar aquest usuari? Ja no en rebràs missatges directes.

## Títols quan no s’ha pogut desar una opció de notificació

chat-notify-failed = Configuració de notificacions
chat-mute-failed = Silencia

## Saltar al primer missatge no llegit

unread-jump-syncing = Sincronitzant…
unread-jump-syncing-percent = Sincronitzant… { $percent }%
unread-jump-unreachable = No s’ha pogut arribar al primer missatge no llegit.

## Emoji personalitzat que no ha carregat

emoji-unavailable-title = Emoji no disponible
emoji-unavailable-text = No s’ha pogut carregar aquest emoji (potser el servidor està fora de línia o s’ha eliminat el fitxer).
emoji-unavailable-why = No s’ha pogut carregar aquest emoji ({ $why }).

## Bloquejar i desbloquejar

block-user-done = Usuari bloquejat
unblock-user-done = Usuari desbloquejat
unblock-user-title = Desbloqueja l’usuari
unblock-user-text = Segur que vols desbloquejar { $name }?
request-accept-failed = No s’ha pogut acceptar
wallpaper-remove-failed = No s’ha tret el fons de pantalla
self-destruct-share-failed = No s’ha canviat el temporitzador d’autodestrucció
self-destruct-unshared = El missatge més recent de { $name } no està configurat per desaparèixer. Potser la seva aplicació encara no comparteix el temporitzador.
wallpaper-processing = Processant la imatge...
wallpaper-bad-image = No s’ha pogut usar aquesta imatge
wallpaper-edit-mode = El mode d’edició està activat.
wallpaper-static-title = Només fons estàtics
wallpaper-static-text = Els fons de Vector no s’animen. Hem agafat el primer fotograma de la teva imatge per usar-lo.
wallpaper-hidden-title = Fons de pantalla
wallpaper-hidden-text = Has definit un fons de pantalla. Si vols veure’l, activa <b>Configuració → Pantalla → Fons de pantalla</b>.
wallpaper-not-sent = No s’ha enviat el fons de pantalla

## Capçalera d’un xat

chat-notes = Notes
chat-notes-subtitle = Notes xifrades per a tu
chat-call = Truca
chat-options = Opcions del xat
chat-menu-self-destruct = Temporitzador d’autodestrucció
chat-menu-auto-translate = Traducció automàtica
chat-menu-edit-channel = Edita el canal
chat-menu-wallpaper-change = Canvia el fons de pantalla
chat-menu-wallpaper-remove = Treu el fons de pantalla

## Durada dels missatges nous

self-destruct-permanent = Permanent
self-destruct-weeks = { $count ->
    [one] { $count } setmana
   *[other] { $count } setmanes
}
self-destruct-days = { $count ->
    [one] { $count } dia
   *[other] { $count } dies
}
self-destruct-hours = { $count ->
    [one] { $count } hora
   *[other] { $count } hores
}
self-destruct-minutes = { $count ->
    [one] { $count } minut
   *[other] { $count } minuts
}
self-destruct-seconds = { $count ->
    [one] { $count } segon
   *[other] { $count } segons
}

## La conversa

chat-timeline = Missatges
day-divider = <b>{ $day }</b>, { $time }
history-loading = Carregant missatges anteriors…
history-failed = No s’han pogut carregar els missatges anteriors
history-retry = Torna-ho a provar
chat-unread-divider = Nou
chat-start-channel-title = Et donem la benvinguda a #{ $name }
chat-start-channel = Aquest és el principi del canal.
chat-start-channel-alone = Aquest és el principi del canal, digues hola! 👋
chat-start-limited = Aquest és el principi del teu historial.
chat-start-notes = Aquest és el principi de les teves notes.
chat-start-dm = Aquest és el principi de la conversa.
unread-jump-lots = Hi ha molt historial sense llegir: vols continuar carregant?
unread-jump-count = { NUMBER($count) }+ missatges nous

## Sol·licitud de missatge

request-title = Sol·licitud de missatge
request-load-pictures = Accepta per carregar multimèdia i perfil
request-load = Accepta per carregar multimèdia
request-block = Bloqueja
request-accept = Accepta
emoji-why-cancelled = Cancel·lat
emoji-why-not-found = No trobat
emoji-why-invalid = Imatge no vàlida
emoji-why-too-large = Imatge massa gran
emoji-why-no-cache = Sense directori de memòria cau
emoji-why-bad-url = URL d’emoji no vàlida
emoji-why-integrity = La imatge no ha superat la comprovació d’integritat
wallpaper-blur = Desenfocament
wallpaper-brightness = Brillantor

## Qui ha reaccionat

react-by-1 = reacció de { $a }
react-by-2 = reacció de { $a } i { $b }
react-by-3 = reacció de { $a }, { $b } i { $c }
react-by-more = { $count ->
    [one] reacció de { $a }, { $b }, { $c } i { $count } més
   *[other] reacció de { $a }, { $b }, { $c } i { $count } més
}
react-details = Fes clic dret per veure’n els detalls

## Botó per tornar al darrer missatge

jump-present = Vés al darrer missatge
jump-new = { $count ->
    [one] { $count } missatge nou
   *[other] { $count } missatges nous
}
jump-new-many = Més de 99 missatges nous
share-choose-chat = Tria un xat on reenviar-ho
system-timer-set = <b>{ $name }</b> ha posat el Temporitzador d’autodestrucció a { $duration }
system-timer-off = <b>{ $name }</b> ha desactivat el Temporitzador d’autodestrucció
self-destruct-channel = Temporitzador del canal ({ $duration })
self-destruct-years = { $count ->
    [one] { $count } any
   *[other] { $count } anys
}
