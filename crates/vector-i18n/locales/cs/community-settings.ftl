### cs: machine-drafted, awaiting review by native speakers.

community-settings-page-overview = Přehled

community-settings-page-relays = Relaye

community-settings-page-roles = Role

community-settings-page-bans = Bany

community-settings-page-audit = Audit log

community-settings-section-identity = Ikona a název
    .keys = ikona avatar logo obrázek název jméno přejmenovat

community-settings-section-banner = Banner
    .keys = banner obálka záhlaví pozadí obrázek

community-settings-section-description = Popis
    .keys = popis o komunitě bio shrnutí

community-settings-section-system-messages = Systémové zprávy
    .keys = systémové zprávy příchod odchod připojil odešel uvítání kanál

community-settings-section-landing-channel = Úvodní kanál
    .keys = úvodní kanál první začátek noví členové pravidla uvítání ověření captcha

community-settings-section-relay-list = Hostující relaye
    .keys = relaye servery hosting síť nostr

community-settings-section-voice-relays = Hlasové relaye
    .keys = hlasové relaye iroh hovory audio

community-settings-section-ban-list = Zabanovaní členové
    .keys = bany zabanovaní odbanovat zablokovaní odebraní

community-settings-section-audit-list = Audit log
    .keys = audit log historie změny akce kdo kdy záznam

community-settings-relay-invalid = To není adresa relaye.

community-settings-relay-scheme = Použij wss://, nebo ws:// pro adresu .onion či .i2p.

community-settings-relay-listed = Tento relay už v seznamu je.

community-settings-voice-relay-scheme = Hlasový relay je adresa https://.

community-settings-voice-relays-max = { $count ->
    [one] Nejvýše { $count } hlasový relay.
    [few] Nejvýše { $count } hlasové relaye.
    [many] Nejvýše { $count } hlasového relaye.
   *[other] Nejvýše { $count } hlasových relayů.
}

community-settings-new = Nové

community-settings-add-banner = Přidat banner

community-settings-no-banner = Žádný banner

community-settings-change-icon = Změnit ikonu

community-settings-change-banner = Změnit banner

community-settings-remove = Odebrat

community-settings-remove-banner = Odebrat banner

community-settings-name = Název komunity

community-settings-icon-hint = Ikona se zobrazuje na bočním panelu a u každé pozvánky. Nejlépe vypadají čtvercové obrázky.

community-settings-description-hint = O čem tato komunita je

community-settings-system-messages = Zprávy o příchodech a odchodech

community-settings-system-messages-hint = V soukromém kanálu je uvidí jen členové, kteří ho mohou číst.

community-settings-landing = Kde noví členové začínají

community-settings-landing-hint = Po připojení se otevře jako první, dokud si nevyberou jiný kanál.

community-settings-landing-first = První kanál, který mohou číst

community-settings-system-messages-off = Vypnuto

community-settings-auth-tip = Co znamená AUTH

community-settings-add = Přidat

community-settings-no-relays = Pro tuto komunitu nejsou zaznamenané žádné relaye.

community-settings-iroh-relays = Používají se veřejné relaye iroh od n0.

community-settings-learn-more = Zjistit více

community-settings-relays-lede = Každá zpráva, kanál a seznam členů této komunity žije na těchto relayích, end-to-end šifrovaně.

community-settings-relays-hint = Nový relay se zkontroluje a dostane celou historii komunity dřív, než se na něj kdokoli přesune, a staré relaye členům řeknou, kam všichni přešli.

community-settings-relay-auth = Auth

community-settings-voice-relays-lede = Hlasové kanály se připojují přes tyto relaye, end-to-end šifrovaně. Každý relay vidí, odkud se volající připojují.

community-settings-no-matches = Nic nenalezeno.

community-settings-no-bans = V této komunitě nikdo není zabanovaný.

community-settings-select-all = Vybrat vše ({ $count })

community-settings-deselect-all = Zrušit výběr všech ({ $count })

community-settings-select-matches = Vybrat nalezené ({ $count })

community-settings-deselect-matches = Zrušit výběr nalezených ({ $count })

community-settings-bans-lede = Zabanovaný člen je v celé komunitě umlčen a nemůže se vrátit, dokud mu není ban zrušen.

community-settings-bans-count = { $count } z { $max }

community-settings-unban-all = Zrušit všechny bany

community-settings-unban = Zrušit ban ({ $count })

community-settings-unbanning = Ruším bany ({ $count })...

community-settings-selected = { $count ->
    [one] Vybrán { $count } člen
    [few] Vybráni { $count } členové
    [many] Vybráno { $count } člena
   *[other] Vybráno { $count } členů
}

community-settings-clear = Zrušit výběr

community-settings-audit-reading = Čtu historii této komunity…

community-settings-audit-empty = Zatím se tu nic nestalo.

community-settings-show-more = Zobrazit více

community-settings-audit-compacted = Část historie před výměnou klíčů, kterou toto zařízení nezažilo, nelze zpětně přečíst.

community-settings-sync-report = Zpráva o synchronizaci

community-settings-refresh = Obnovit

community-settings-audit-lede = Každá změna v této komunitě, podepsaná tím, kdo ji provedl.

community-settings-saving-progress = Ukládám { $percent } %

community-settings-saving = Ukládám...

community-settings-save-before-closing = Před zavřením ulož nebo obnov své změny

community-settings-unsaved = Máš neuložené změny

community-settings-reset = Obnovit

community-settings-save = Uložit změny

community-settings-unnamed = Komunita

community-settings-report-reading = Čtu řídicí rovinu…

community-settings-report-flagged = Stojí za pozornost

community-settings-report-full = Úplná zpráva

community-settings-report-lede = Jak toto zařízení komunitu vidí. Jen verze a krátká ID, bezpečné ke sdílení.

community-settings-report-close = Zavřít

community-settings-report-copy = Kopírovat zprávu

community-settings-not-deleted = Nesmazáno

community-settings-not-deleted-text = Název se neshodoval, takže se nic nezměnilo.

community-settings-delete-failed = Smazání se nezdařilo

community-settings-leave-failed = Opuštění se nezdařilo

community-settings-auth-title = Tento relay používá AUTH

community-settings-auth-text = Relaye s AUTH žádají každou aplikaci o přihlášení pomocí jejího Nostr klíče. Vector se přihlásí jako ty, takže relay může při každém připojení propojit tvé npub s touto komunitou. Bez AUTH vidí relay tuto komunitu jen přes anonymní klíče Concordu.

    Pro rychlejší připojení a více soukromí používej relaye bez AUTH.

community-settings-relays-max = Nejvýše { $max } relayů.

community-settings-relays-checking = Kontroluji nové relaye

community-settings-relay-refused = Tento relay nemůže komunitu hostovat

community-settings-relay-cant-hold = { $relay } nemůže tuto komunitu pojmout.

community-settings-move-title = Než se komunita přesune

community-settings-move-text = { $cautions }<br><br>Přesto přesunout?

community-settings-move-anyway = Přesto přesunout

community-settings-moving = Přesouvám na nové relaye

community-settings-moved = Všichni komunitu na nové relaye následují

community-settings-moved-gaps = Přesunuto, s několika mezerami

community-settings-unban-failed = Zrušení banu se nezdařilo

community-settings-report-copied = Zpráva o synchronizaci zkopírována

community-settings-report-unread = Zprávu se nepodařilo přečíst.

community-settings-audit-unread = Audit log se nepodařilo přečíst.

community-settings-caution-throttled = { $relays } zpomalil(y) krátkou dávku testovacích událostí. Komunita na relayi s omezením rychlosti může při vytížení zahazovat příspěvky a ztrácet synchronizaci.

community-settings-caution-tor = { $count ->
    [one] { $relays } je dostupný jen přes Tor. Členové používající Vector přes Standard nebo I2P se k němu nedostanou.
    [few] { $relays } jsou dostupné jen přes Tor. Členové používající Vector přes Standard nebo I2P se k nim nedostanou.
    [many] { $relays } jsou dostupné jen přes Tor. Členové používající Vector přes Standard nebo I2P se k nim nedostanou.
   *[other] { $relays } jsou dostupné jen přes Tor. Členové používající Vector přes Standard nebo I2P se k nim nedostanou.
}

community-settings-caution-tor-last = { $count ->
    [one] { $relays } je dostupný jen přes Tor. Členové používající Vector přes Standard nebo I2P se k němu nedostanou a bez dalšího relaye by o tuto komunitu přišli.
    [few] { $relays } jsou dostupné jen přes Tor. Členové používající Vector přes Standard nebo I2P se k nim nedostanou a bez dalšího relaye by o tuto komunitu přišli.
    [many] { $relays } jsou dostupné jen přes Tor. Členové používající Vector přes Standard nebo I2P se k nim nedostanou a bez dalšího relaye by o tuto komunitu přišli.
   *[other] { $relays } jsou dostupné jen přes Tor. Členové používající Vector přes Standard nebo I2P se k nim nedostanou a bez dalšího relaye by o tuto komunitu přišli.
}

community-settings-caution-i2p = { $count ->
    [one] { $relays } je dostupný jen přes I2P. Členové používající Vector přes Standard nebo Tor se k němu nedostanou.
    [few] { $relays } jsou dostupné jen přes I2P. Členové používající Vector přes Standard nebo Tor se k nim nedostanou.
    [many] { $relays } jsou dostupné jen přes I2P. Členové používající Vector přes Standard nebo Tor se k nim nedostanou.
   *[other] { $relays } jsou dostupné jen přes I2P. Členové používající Vector přes Standard nebo Tor se k nim nedostanou.
}

community-settings-caution-i2p-last = { $count ->
    [one] { $relays } je dostupný jen přes I2P. Členové používající Vector přes Standard nebo Tor se k němu nedostanou a bez dalšího relaye by o tuto komunitu přišli.
    [few] { $relays } jsou dostupné jen přes I2P. Členové používající Vector přes Standard nebo Tor se k nim nedostanou a bez dalšího relaye by o tuto komunitu přišli.
    [many] { $relays } jsou dostupné jen přes I2P. Členové používající Vector přes Standard nebo Tor se k nim nedostanou a bez dalšího relaye by o tuto komunitu přišli.
   *[other] { $relays } jsou dostupné jen přes I2P. Členové používající Vector přes Standard nebo Tor se k nim nedostanou a bez dalšího relaye by o tuto komunitu přišli.
}

community-art-upload-stopped = Nahrávání se zastavilo

community-art-icon-failed = Ikonu se nepodařilo aktualizovat

community-art-pick-icon = Vyber ikonu komunity

community-art-pick-image = Vyber obrázek

community-art-unreadable = Tento obrázek se nepodařilo přečíst
