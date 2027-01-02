community-settings-page-overview = Prehľad
community-settings-page-relays = Relé
community-settings-page-roles = Roly
community-settings-page-bans = Bany
community-settings-page-audit = Denník auditu

community-settings-section-identity = Ikona a názov
    .keys = ikona avatar logo obrázok obrazok názov nazov titulok premenovať premenovat
community-settings-section-banner = Banner
    .keys = banner obal hlavička hlavicka obrázok obrazok pozadie
community-settings-section-description = Popis
    .keys = popis o nás bio zhrnutie
community-settings-section-system-messages = Systémové správy
    .keys = systémové správy systemove pripojenie odchod vitaj kanál kanal
community-settings-section-landing-channel = Úvodný kanál
    .keys = úvodný kanál uvodny prvý začiatok noví členovia pravidlá vitaj overenie captcha
community-settings-section-relay-list = Hostiteľské relé
    .keys = relé rele servery hosting sieť siet nostr
community-settings-section-voice-relays = Hlasové relé
    .keys = hlasové relé rele hlas iroh hovory zvuk
community-settings-section-ban-list = Zabanovaní členovia
    .keys = bany zabanovaní odbanovať zablokovaní odstránení
community-settings-section-audit-list = Denník auditu
    .keys = audit denník dennik história historia zmeny akcie kto kedy záznam

community-settings-relay-invalid = Toto nie je adresa relé.
community-settings-relay-scheme = Použi wss://, alebo ws:// pre adresu .onion či .i2p.
community-settings-relay-listed = Toto relé je už v zozname.
community-settings-voice-relay-scheme = Hlasové relé je adresa https://.
community-settings-voice-relays-max = { $count ->
    [one] Najviac { $count } hlasové relé.
    [few] Najviac { $count } hlasové relé.
    [many] Najviac { $count } hlasového relé.
   *[other] Najviac { $count } hlasových relé.
}

community-settings-new = Nové
community-settings-add-banner = Pridať banner
community-settings-no-banner = Bez bannera
community-settings-change-icon = Zmeniť ikonu
community-settings-change-banner = Zmeniť banner
community-settings-remove = Odstrániť
community-settings-remove-banner = Odstrániť banner
community-settings-name = Názov komunity
community-settings-icon-hint = Ikona sa zobrazuje v bočnom paneli a pri každej pozvánke. Najlepšie sa orezávajú štvorcové obrázky.
community-settings-description-hint = O čom táto komunita je
community-settings-system-messages = Správy o pripojení a odchode
community-settings-system-messages-hint = V súkromnom kanáli ich vidia len členovia, ktorí ho môžu čítať.
community-settings-landing = Kde noví členovia začínajú
community-settings-landing-hint = Otvorí sa ako prvý po pripojení, kým si nevyberú iný kanál.
community-settings-landing-first = Prvý kanál, ktorý môžu čítať
community-settings-system-messages-off = Vypnuté

community-settings-auth-tip = Čo znamená AUTH
community-settings-add = Pridať
community-settings-no-relays = Pre túto komunitu nie sú zaznamenané žiadne relé.
community-settings-iroh-relays = Používajú sa verejné relé iroh, ktoré prevádzkuje n0.
community-settings-learn-more = Zistiť viac
community-settings-relays-lede = Každá správa, kanál a zoznam členov tejto komunity žije na týchto relé, end-to-end šifrované.
community-settings-relays-hint = Nové relé sa skontroluje a dostane celú históriu komunity skôr, než sa tam niekto presunie, a stará relé členom povedia, kam všetci prešli.
community-settings-relay-auth = Auth
community-settings-voice-relays-lede = Hlasové kanály sa pripájajú cez tieto relé, end-to-end šifrované. Každé relé vidí, odkiaľ sa volajúci pripájajú.

community-settings-no-matches = Žiadne zhody.
community-settings-no-bans = V tejto komunite nie je nikto zabanovaný.
community-settings-select-all = Vybrať všetko ({ $count })
community-settings-deselect-all = Zrušiť výber všetkého ({ $count })
community-settings-select-matches = Vybrať zhody ({ $count })
community-settings-deselect-matches = Zrušiť výber zhôd ({ $count })
community-settings-bans-lede = Zabanovaný člen je v celej komunite umlčaný a nemôže sa znova pripojiť, kým mu ban nezrušíš.
community-settings-bans-count = { $count } z { $max }
community-settings-unban-all = Zrušiť všetky bany
community-settings-unban = Zrušiť ban ({ $count })
community-settings-unbanning = Ruším ban ({ $count })...
community-settings-selected = { $count ->
    [one] Vybraný { $count } člen
    [few] Vybraní { $count } členovia
    [many] Vybraného { $count } člena
   *[other] Vybraných { $count } členov
}
community-settings-clear = Vymazať

community-settings-audit-reading = Číta sa história tejto komunity…
community-settings-audit-empty = Zatiaľ sa tu nič nestalo.
community-settings-show-more = Zobraziť viac
community-settings-audit-compacted = Časť histórie spred výmeny kľúčov, pri ktorej toto zariadenie nebolo, sa nedá načítať.
community-settings-sync-report = Správa o synchronizácii
community-settings-refresh = Obnoviť
community-settings-audit-lede = Každá zmena v tejto komunite, podpísaná tým, kto ju urobil.

community-settings-saving-progress = Ukladá sa { $percent }%
community-settings-saving = Ukladá sa...
community-settings-save-before-closing = Pred zatvorením ulož alebo resetuj zmeny
community-settings-unsaved = Máš neuložené zmeny
community-settings-reset = Resetovať
community-settings-save = Uložiť zmeny

community-settings-unnamed = Komunita

community-settings-report-reading = Číta sa riadiaca rovina…
community-settings-report-flagged = Stojí za pozornosť
community-settings-report-full = Úplná správa
community-settings-report-lede = Ako toto zariadenie číta komunitu. Iba verzie a krátke ID, bezpečné na zdieľanie.
community-settings-report-close = Zavrieť
community-settings-report-copy = Kopírovať správu

community-settings-not-deleted = Neodstránené
community-settings-not-deleted-text = Názov nesedel, takže sa nič nezmenilo.
community-settings-delete-failed = Odstránenie zlyhalo
community-settings-leave-failed = Opustenie zlyhalo

community-settings-auth-title = Toto relé používa AUTH
community-settings-auth-text = Relé s AUTH žiadajú každú aplikáciu, aby sa prihlásila svojím kľúčom Nostr. Vector sa prihlási ako ty, takže relé môže pri každom pripojení prepojiť tvoj npub s touto komunitou. Bez AUTH vidí relé túto komunitu iba cez anonymné kľúče Concord.

    Pre rýchlejšie pripojenie a viac súkromia používaj relé bez AUTH.
community-settings-relays-max = Najviac { $max } relé.
community-settings-relays-checking = Kontrolujem nové relé
community-settings-relay-refused = Toto relé nemôže hostiť komunitu
community-settings-relay-cant-hold = { $relay } nemôže uchovávať túto komunitu.
community-settings-move-title = Skôr než sa komunita presunie
community-settings-move-text = { $cautions }<br><br>Presunúť aj tak?
community-settings-move-anyway = Presunúť aj tak
community-settings-moving = Presúva sa na nové relé
community-settings-moved = Všetci budú komunitu nasledovať na nové relé
community-settings-moved-gaps = Presunuté, s niekoľkými medzerami
community-settings-unban-failed = Zrušenie banu zlyhalo
community-settings-report-copied = Správa o synchronizácii skopírovaná
community-settings-report-unread = Správu sa nepodarilo prečítať.
community-settings-audit-unread = Denník auditu sa nepodarilo prečítať.

community-settings-caution-throttled = { $relays } spomalilo krátku dávku testovacích udalostí. Komunita na relé s obmedzením rýchlosti môže strácať príspevky a pri vyťažení sa rozsynchronizovať.
community-settings-caution-tor = { $count ->
    [one] { $relays } je dostupné iba cez Tor. Členovia, ktorí používajú Vector cez Štandardné alebo I2P, sa k nemu nedostanú.
    [few] { $relays } sú dostupné iba cez Tor. Členovia, ktorí používajú Vector cez Štandardné alebo I2P, sa k nim nedostanú.
    [many] { $relays } sú dostupné iba cez Tor. Členovia, ktorí používajú Vector cez Štandardné alebo I2P, sa k nim nedostanú.
   *[other] { $relays } sú dostupné iba cez Tor. Členovia, ktorí používajú Vector cez Štandardné alebo I2P, sa k nim nedostanú.
}
community-settings-caution-tor-last = { $count ->
    [one] { $relays } je dostupné iba cez Tor. Členovia, ktorí používajú Vector cez Štandardné alebo I2P, sa k nemu nedostanú a bez ďalšieho relé by o túto komunitu prišli.
    [few] { $relays } sú dostupné iba cez Tor. Členovia, ktorí používajú Vector cez Štandardné alebo I2P, sa k nim nedostanú a bez ďalšieho relé by o túto komunitu prišli.
    [many] { $relays } sú dostupné iba cez Tor. Členovia, ktorí používajú Vector cez Štandardné alebo I2P, sa k nim nedostanú a bez ďalšieho relé by o túto komunitu prišli.
   *[other] { $relays } sú dostupné iba cez Tor. Členovia, ktorí používajú Vector cez Štandardné alebo I2P, sa k nim nedostanú a bez ďalšieho relé by o túto komunitu prišli.
}
community-settings-caution-i2p = { $count ->
    [one] { $relays } je dostupné iba cez I2P. Členovia, ktorí používajú Vector cez Štandardné alebo Tor, sa k nemu nedostanú.
    [few] { $relays } sú dostupné iba cez I2P. Členovia, ktorí používajú Vector cez Štandardné alebo Tor, sa k nim nedostanú.
    [many] { $relays } sú dostupné iba cez I2P. Členovia, ktorí používajú Vector cez Štandardné alebo Tor, sa k nim nedostanú.
   *[other] { $relays } sú dostupné iba cez I2P. Členovia, ktorí používajú Vector cez Štandardné alebo Tor, sa k nim nedostanú.
}
community-settings-caution-i2p-last = { $count ->
    [one] { $relays } je dostupné iba cez I2P. Členovia, ktorí používajú Vector cez Štandardné alebo Tor, sa k nemu nedostanú a bez ďalšieho relé by o túto komunitu prišli.
    [few] { $relays } sú dostupné iba cez I2P. Členovia, ktorí používajú Vector cez Štandardné alebo Tor, sa k nim nedostanú a bez ďalšieho relé by o túto komunitu prišli.
    [many] { $relays } sú dostupné iba cez I2P. Členovia, ktorí používajú Vector cez Štandardné alebo Tor, sa k nim nedostanú a bez ďalšieho relé by o túto komunitu prišli.
   *[other] { $relays } sú dostupné iba cez I2P. Členovia, ktorí používajú Vector cez Štandardné alebo Tor, sa k nim nedostanú a bez ďalšieho relé by o túto komunitu prišli.
}

community-art-upload-stopped = Nahrávanie sa zastavilo
community-art-icon-failed = Ikonu sa nepodarilo aktualizovať
community-art-pick-icon = Vybrať ikonu komunity
community-art-pick-image = Vybrať obrázok
community-art-unreadable = Tento obrázok sa nepodarilo prečítať
