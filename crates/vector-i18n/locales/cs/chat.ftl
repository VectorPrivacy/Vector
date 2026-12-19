### cs: machine-drafted, awaiting review by native speakers.

day-today = Dnes

day-yesterday = Včera

typing-dm = Píše...

typing-group = { $count ->
    [1] { $first } píše...
    [2] { $first } a { $second } píšou...
    [3] { $first }, { $second } a { $third } píšou...
   *[other] Píše několik lidí...
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> píše
    [2] <b>{ $first }</b> a <b>{ $second }</b> píšou
    [3] <b>{ $first }</b>, <b>{ $second }</b> a <b>{ $third }</b> píšou
   *[other] Píše několik lidí
}

hidden-blocked = Zablokovaná zpráva

hidden-unauthorized = Neoprávněný autor

hidden-no-send = Odesláno tam, kde nemůže psát

hidden-timed-out = Odesláno během timeoutu

hidden-blocked-run = { $count ->
    [one] { $count } zablokovaná zpráva
    [few] { $count } zablokované zprávy
    [many] { $count } zablokované zprávy
   *[other] { $count } zablokovaných zpráv
}

hidden-hide = { $what } · Skrýt

system-left = <b>{ $name }</b> odešel(a)

system-joined = <b>{ $name }</b> se připojil(a)

system-joined-via = <b>{ $name }</b> se připojil(a) přes { $link }

system-removed = <b>{ $name }</b> byl(a) odebrán(a)

system-wallpaper-changed = { $count ->
    [one] <b>{ $name }</b> změnil(a) tapetu
    [few] <b>{ $name }</b> změnil(a) tapetu { $count }×
    [many] <b>{ $name }</b> změnil(a) tapetu { $count }×
   *[other] <b>{ $name }</b> změnil(a) tapetu { $count }×
}

system-wallpaper-removed = { $count ->
    [one] <b>{ $name }</b> odebral(a) tapetu
    [few] <b>{ $name }</b> odebral(a) tapetu { $count }×
    [many] <b>{ $name }</b> odebral(a) tapetu { $count }×
   *[other] <b>{ $name }</b> odebral(a) tapetu { $count }×
}

system-pins-modified = { $count ->
    [one] <b>{ $name }</b> upravil(a) připnuté zprávy
    [few] <b>{ $name }</b> upravil(a) připnuté zprávy { $count }×
    [many] <b>{ $name }</b> upravil(a) připnuté zprávy { $count }×
   *[other] <b>{ $name }</b> upravil(a) připnuté zprávy { $count }×
}

system-timer-set = <b>{ $name }</b> nastavil(a) časovač samodestrukce na { $duration }

system-timer-off = <b>{ $name }</b> vypnul(a) časovač samodestrukce

system-via-tip = Pozvánkový odkaz od { $name }

compose-lock-blocked = Odblokuj pro odesílání zpráv

compose-lock-dissolved = Tato komunita byla zrušena.

compose-lock-no-permission = V tomto kanálu nemůžeš psát

compose-lock-key-pending = Tvůj klíč pro psaní sem je na cestě

compose-lock-timed-out = Máš timeout do { $until }

chat-end-blocked = Zablokováno: nebudeš od něj dostávat nové zprávy

chat-end-dissolved = Tuto komunitu zrušil vlastník.

chat-end-dissolved-named = Komunitu { $name } zrušil vlastník.

wallpaper-remove-title = Odebrat tapetu?

wallpaper-remove-text = Tapeta se odebere a vrátí se výchozí motiv. Změna se synchronizuje s tvým kontaktem a tvými dalšími zařízeními.

wallpaper-uploading = Nahrávám…

wallpaper-uploading-percent = Nahrávám… { $percent }%

block-user-title = Zablokovat uživatele

block-user-text = Opravdu chceš tohoto uživatele zablokovat? Už od něj nebudeš dostávat žádné DM.

chat-notify-failed = Nastavení oznámení

chat-mute-failed = Ztlumení

unread-jump-syncing = Synchronizuji…

unread-jump-syncing-percent = Synchronizuji… { $percent }%

unread-jump-unreachable = K první nepřečtené zprávě se nepodařilo dostat.

emoji-unavailable-title = Emoji není dostupné

emoji-unavailable-text = Toto emoji se nepodařilo načíst (server může být offline, nebo byl soubor odstraněn).

emoji-unavailable-why = Toto emoji se nepodařilo načíst ({ $why }).

block-user-done = Uživatel zablokován

unblock-user-done = Uživatel odblokován

unblock-user-title = Odblokovat uživatele

unblock-user-text = Opravdu chceš odblokovat uživatele { $name }?

request-accept-failed = Přijetí se nezdařilo

wallpaper-remove-failed = Tapeta nebyla odebrána

wallpaper-processing = Zpracovávám obrázek...

wallpaper-bad-image = Tento obrázek nelze použít

wallpaper-edit-mode = Režim úprav je zapnutý.

wallpaper-static-title = Pouze statické tapety

wallpaper-static-text = Tapety ve Vectoru se nehýbou. Místo toho jsme použili první snímek tvého obrázku.

wallpaper-hidden-title = Tapeta na pozadí

wallpaper-hidden-text = Tapeta je nastavená. Pokud ji chceš vidět, zapni <b>Nastavení → Zobrazení → Tapeta na pozadí</b>.

wallpaper-not-sent = Tapeta nebyla odeslána

chat-notes = Poznámky

chat-notes-subtitle = Šifrované poznámky pro sebe

chat-call = Hovor

chat-options = Možnosti chatu

chat-menu-self-destruct = Časovač samodestrukce

chat-menu-auto-translate = Automatický překlad

chat-menu-edit-channel = Upravit kanál

chat-menu-wallpaper-change = Změnit tapetu

chat-menu-wallpaper-remove = Odebrat tapetu

self-destruct-permanent = Trvale

self-destruct-channel = Časovač kanálu ({ $duration })

self-destruct-years = { $count ->
    [one] { $count } rok
    [few] { $count } roky
    [many] { $count } roku
   *[other] { $count } let
}

self-destruct-weeks = { $count ->
    [one] { $count } týden
    [few] { $count } týdny
    [many] { $count } týdne
   *[other] { $count } týdnů
}

self-destruct-days = { $count ->
    [one] { $count } den
    [few] { $count } dny
    [many] { $count } dne
   *[other] { $count } dnů
}

self-destruct-hours = { $count ->
    [one] { $count } hodina
    [few] { $count } hodiny
    [many] { $count } hodiny
   *[other] { $count } hodin
}

self-destruct-minutes = { $count ->
    [one] { $count } minuta
    [few] { $count } minuty
    [many] { $count } minuty
   *[other] { $count } minut
}

self-destruct-seconds = { $count ->
    [one] { $count } sekunda
    [few] { $count } sekundy
    [many] { $count } sekundy
   *[other] { $count } sekund
}

chat-timeline = Zprávy

day-divider = <b>{ $day }</b>, { $time }

history-loading = Načítám starší zprávy…

history-failed = Starší zprávy se nepodařilo načíst

history-retry = Zkusit znovu

chat-unread-divider = Nové

chat-start-channel-title = Vítej v #{ $name }

chat-start-channel = Tohle je začátek kanálu.

chat-start-channel-alone = Tohle je úplný začátek kanálu, pozdravte se! 👋

chat-start-limited = Tohle je začátek tvé historie.

chat-start-notes = Tohle je začátek tvých poznámek.

chat-start-dm = Tohle je začátek vaší konverzace.

unread-jump-lots = Hodně nepřečtené historie: načítat dál?

unread-jump-count = { NUMBER($count) }+ nových zpráv

request-title = Žádost o konverzaci

request-load-pictures = Přijmi pro načtení médií a profilu

request-load = Přijmi pro načtení médií

request-block = Zablokovat

request-accept = Přijmout

emoji-why-cancelled = Zrušeno

emoji-why-not-found = Nenalezeno

emoji-why-invalid = Neplatný obrázek

emoji-why-too-large = Obrázek je příliš velký

emoji-why-no-cache = Chybí složka cache

emoji-why-bad-url = Neplatná URL emoji

emoji-why-integrity = Obrázek neprošel kontrolou integrity

wallpaper-blur = Rozostření

wallpaper-brightness = Jas

react-by-1 = reagoval(a) { $a }

react-by-2 = reagovali { $a } a { $b }

react-by-3 = reagovali { $a }, { $b } a { $c }

react-by-more = { $count ->
    [one] reagovali { $a }, { $b }, { $c } a { $count } další
    [few] reagovali { $a }, { $b }, { $c } a { $count } další
    [many] reagovali { $a }, { $b }, { $c } a { $count } dalších
   *[other] reagovali { $a }, { $b }, { $c } a { $count } dalších
}

react-details = Podrobnosti pravým klikem

jump-present = Přejít na nejnovější

jump-new = { $count ->
    [one] { $count } nová zpráva
    [few] { $count } nové zprávy
    [many] { $count } nové zprávy
   *[other] { $count } nových zpráv
}

jump-new-many = 99+ nových zpráv

share-choose-chat = Vyber chat, kam to přeposlat
