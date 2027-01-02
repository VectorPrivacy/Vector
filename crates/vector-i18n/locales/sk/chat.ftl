day-today = Dnes
day-yesterday = Včera

typing-dm = Píše...

typing-group = { $count ->
    [1] { $first } píše...
    [2] { $first } a { $second } píšu...
    [3] { $first }, { $second } a { $third } píšu...
   *[other] Píše viacero ľudí...
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> píše
    [2] <b>{ $first }</b> a <b>{ $second }</b> píšu
    [3] <b>{ $first }</b>, <b>{ $second }</b> a <b>{ $third }</b> píšu
    [few] { $count } ľudia píšu
    [many] { $count } človeka píše
   *[other] { $count } ľudí píše
}
doing-recording = <b>{ $name }</b> nahráva hlasovú správu
doing-recording-short = <b>{ $name }</b> nahráva
doing-sending-file = <b>{ $name }</b> posiela súbor
doing-sending-image = <b>{ $name }</b> posiela obrázok
doing-sending-video = <b>{ $name }</b> posiela video
doing-sending-audio = <b>{ $name }</b> posiela zvukový súbor
doing-sending-voice = <b>{ $name }</b> posiela hlasovú správu
doing-and-others = { $said }, { $count ->
    [one] ešte { $count } človek píše
    [few] ešte { $count } ľudia píšu
    [many] ešte { $count } človeka píše
   *[other] ešte { $count } ľudí píše
}
doing-as-yapping = <b>{ $name }</b> trkoce
doing-as-scribing = <b>{ $name }</b> čarbe
doing-as-pondering = <b>{ $name }</b> hĺba
doing-as-waffling = <b>{ $name }</b> melie dokola
doing-as-spilling-tea = <b>{ $name }</b> roznáša klebety
doing-as-ranting = <b>{ $name }</b> frfle
doing-as-cooking = <b>{ $name }</b> niečo kuchtí
doing-as-scheming = <b>{ $name }</b> kuje pikle
doing-as-strongly-debating = <b>{ $name }</b> vášnivo sa háda
doing-as-daydreaming = <b>{ $name }</b> lieta v oblakoch
doing-as-overthinking = <b>{ $name }</b> priveľmi dumá
doing-as-typing-with-paws = <b>{ $name }</b> ťuká labkami
doing-words-typing = píše
doing-words-yapping = trkoce
doing-words-scribing = čarbe
doing-words-pondering = hĺba
doing-words-waffling = melie dokola
doing-words-spilling-tea = roznáša klebety
doing-words-ranting = frfle
doing-words-cooking = niečo kuchtí
doing-words-scheming = kuje pikle
doing-words-strongly-debating = vášnivo sa háda
doing-words-daydreaming = lieta v oblakoch
doing-words-overthinking = priveľmi dumá
doing-words-typing-with-paws = ťuká labkami
doing-own-hint = chystá pomstu
doing-preview-recording = Nahráva sa hlasová správa...
doing-preview-file = Posiela sa súbor...
doing-preview-image = Posiela sa obrázok...
doing-preview-video = Posiela sa video...
doing-preview-audio = Posiela sa zvukový súbor...
doing-preview-voice = Posiela sa hlasová správa...

hidden-blocked = Zablokovaná správa
hidden-unauthorized = Neoprávnený odosielateľ
hidden-no-send = Odoslané tam, kde nemôže písať
hidden-timed-out = Odoslané počas dočasného umlčania
hidden-blocked-run = { $count ->
    [one] { $count } zablokovaná správa
    [few] { $count } zablokované správy
    [many] { $count } zablokovanej správy
   *[other] { $count } zablokovaných správ
}
hidden-hide = { $what } · Skryť

system-left = <b>{ $name }</b> odišiel
system-joined = <b>{ $name }</b> sa pripojil
system-joined-via = <b>{ $name }</b> sa pripojil cez { $link }
system-removed = <b>{ $name }</b> bol odstránený
system-wallpaper-changed = { $count ->
    [one] <b>{ $name }</b> zmenil tapetu
    [few] <b>{ $name }</b> zmenil tapetu { $count }-krát
    [many] <b>{ $name }</b> zmenil tapetu { $count }-krát
   *[other] <b>{ $name }</b> zmenil tapetu { $count }-krát
}
system-wallpaper-removed = { $count ->
    [one] <b>{ $name }</b> odstránil tapetu
    [few] <b>{ $name }</b> odstránil tapetu { $count }-krát
    [many] <b>{ $name }</b> odstránil tapetu { $count }-krát
   *[other] <b>{ $name }</b> odstránil tapetu { $count }-krát
}
system-pins-modified = { $count ->
    [one] <b>{ $name }</b> upravil Pripnuté
    [few] <b>{ $name }</b> upravil Pripnuté { $count }-krát
    [many] <b>{ $name }</b> upravil Pripnuté { $count }-krát
   *[other] <b>{ $name }</b> upravil Pripnuté { $count }-krát
}
system-hide-title = { $count ->
    [one] Skryť túto systémovú správu?
    [few] Skryť tieto { $count } systémové správy?
    [many] Skryť týchto { $count } systémovej správy?
   *[other] Skryť týchto { $count } systémových správ?
}
system-hide-text = { $count ->
    [one] Natrvalo skryje túto systémovú správu pre všetkých v komunite. Nedá sa to vrátiť späť.
   *[other] Natrvalo skryje tieto systémové správy pre všetkých v komunite. Nedá sa to vrátiť späť.
}
system-via-tip = Pozývací odkaz od { $name }

compose-lock-blocked = Odblokuj, ak chceš posielať správy
compose-lock-dissolved = Táto komunita bola zrušená.
compose-lock-no-permission = V tomto kanáli nemôžeš posielať správy
compose-lock-key-pending = Tvoj kľúč na písanie sem je na ceste
compose-lock-timed-out = Máš dočasné umlčanie do { $until }

chat-end-blocked = Zablokované: nové správy od tohto kontaktu nebudeš dostávať
chat-end-dissolved = Túto komunitu zrušil vlastník.
chat-end-dissolved-named = { $name } zrušil vlastník.

wallpaper-remove-title = Odstrániť tapetu?
wallpaper-remove-text = Tapeta sa odstráni a vráti sa predvolený motív. Táto zmena sa synchronizuje s tvojím kontaktom a ostatnými zariadeniami.
wallpaper-uploading = Nahrávam…
wallpaper-uploading-percent = Nahrávam… { $percent }%

block-user-title = Zablokovať používateľa
block-user-text = Naozaj chceš zablokovať tohto používateľa? Už od neho nebudeš dostávať priame správy.

chat-notify-failed = Nastavenia upozornení
chat-mute-failed = Stlmenie

unread-jump-syncing = Synchronizuje sa…
unread-jump-syncing-percent = Synchronizuje sa… { $percent }%
unread-jump-unreachable = Prvú neprečítanú správu sa nepodarilo nájsť.

emoji-unavailable-title = Emoji nie je dostupné
emoji-unavailable-text = Toto emoji sa nepodarilo načítať (hostiteľ môže byť offline alebo bol súbor odstránený).
emoji-unavailable-why = Toto emoji sa nepodarilo načítať ({ $why }).

block-user-done = Používateľ zablokovaný
unblock-user-done = Používateľ odblokovaný
unblock-user-title = Odblokovať používateľa
unblock-user-text = Naozaj chceš odblokovať používateľa { $name }?
request-accept-failed = Prijatie zlyhalo
wallpaper-remove-failed = Tapeta nebola odstránená
self-destruct-share-failed = Časovač samodeštrukcie sa nezmenil
self-destruct-unshared = { $name }: najnovšia správa nemá nastavené zmiznutie. Aplikácia tejto osoby možno časovač ešte nezdieľa.
wallpaper-processing = Spracúva sa obrázok...
wallpaper-bad-image = Tento obrázok sa nedá použiť
wallpaper-edit-mode = Režim úprav je zapnutý.
wallpaper-static-title = Iba statické tapety
wallpaper-static-text = Tapety vo Vectore sa nehýbu. Použili sme prvý snímok tvojho obrázka.
wallpaper-hidden-title = Tapeta na pozadí
wallpaper-hidden-text = Tapeta je nastavená. Ak ju chceš vidieť, zapni <b>Nastavenia → Zobrazenie → Tapeta na pozadí</b>.
wallpaper-not-sent = Tapeta nebola odoslaná

chat-notes = Poznámky
chat-notes-subtitle = Šifrované poznámky pre seba
chat-call = Hovor
chat-options = Možnosti chatu
chat-menu-self-destruct = Časovač samodeštrukcie
chat-menu-auto-translate = Automatický preklad
chat-menu-edit-channel = Upraviť kanál
chat-menu-wallpaper-change = Zmeniť tapetu
chat-menu-wallpaper-remove = Odstrániť tapetu

self-destruct-permanent = Trvalé
self-destruct-weeks = { $count ->
    [one] { $count } týždeň
    [few] { $count } týždne
    [many] { $count } týždňa
   *[other] { $count } týždňov
}
self-destruct-days = { $count ->
    [one] { $count } deň
    [few] { $count } dni
    [many] { $count } dňa
   *[other] { $count } dní
}
self-destruct-hours = { $count ->
    [one] { $count } hodina
    [few] { $count } hodiny
    [many] { $count } hodiny
   *[other] { $count } hodín
}
self-destruct-minutes = { $count ->
    [one] { $count } minúta
    [few] { $count } minúty
    [many] { $count } minúty
   *[other] { $count } minút
}
self-destruct-seconds = { $count ->
    [one] { $count } sekunda
    [few] { $count } sekundy
    [many] { $count } sekundy
   *[other] { $count } sekúnd
}

chat-timeline = Správy
day-divider = <b>{ $day }</b>, { $time }
history-loading = Načítavam staršie správy…
history-failed = Staršie správy sa nepodarilo načítať
history-retry = Skúsiť znova
chat-unread-divider = Nové
chat-start-channel-title = Vitaj v #{ $name }
chat-start-channel = Toto je začiatok kanála.
chat-start-channel-alone = Toto je úplný začiatok kanála, pozdrav! 👋
chat-start-limited = Toto je začiatok tvojej histórie.
chat-start-notes = Toto je začiatok tvojich poznámok.
chat-start-dm = Toto je začiatok vašej konverzácie.
unread-jump-lots = Veľa neprečítanej histórie: pokračovať v načítavaní?
unread-jump-count = { NUMBER($count) }+ nových správ

request-title = Žiadosť o správu
request-load-pictures = Prijmi a načítaj médiá a profil
request-load = Prijmi a načítaj médiá
request-block = Zablokovať
request-accept = Prijať
emoji-why-cancelled = Zrušené
emoji-why-not-found = Nenájdené
emoji-why-invalid = Neplatný obrázok
emoji-why-too-large = Obrázok je príliš veľký
emoji-why-no-cache = Chýba adresár vyrovnávacej pamäte
emoji-why-bad-url = Neplatná adresa emoji
emoji-why-integrity = Obrázok neprešiel kontrolou integrity
wallpaper-blur = Rozostrenie
wallpaper-brightness = Jas

react-by-1 = reakcia od { $a }
react-by-2 = reakcia od { $a } a { $b }
react-by-3 = reakcia od { $a }, { $b } a { $c }
react-by-more = { $count ->
    [one] reakcia od { $a }, { $b }, { $c } a { $count } ďalšieho
    [few] reakcia od { $a }, { $b }, { $c } a { $count } ďalších
    [many] reakcia od { $a }, { $b }, { $c } a { $count } ďalšieho
   *[other] reakcia od { $a }, { $b }, { $c } a { $count } ďalších
}
react-details = Podrobnosti zobrazíš pravým klikom

jump-present = Skočiť na najnovšie
jump-new = { $count ->
    [one] { $count } nová správa
    [few] { $count } nové správy
    [many] { $count } novej správy
   *[other] { $count } nových správ
}
jump-new-many = 99+ nových správ
share-choose-chat = Vyber chat, kam to poslať

system-timer-set = <b>{ $name }</b> nastavil časovač samodeštrukcie na { $duration }
system-timer-off = <b>{ $name }</b> vypol časovač samodeštrukcie
self-destruct-channel = Časovač kanála ({ $duration })
self-destruct-years = { $count ->
    [one] { $count } rok
    [few] { $count } roky
    [many] { $count } roka
   *[other] { $count } rokov
}
