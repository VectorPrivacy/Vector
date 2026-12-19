### hu: machine-drafted, awaiting review by native speakers.

community-settings-page-overview = Áttekintés

community-settings-page-relays = Relék

community-settings-page-roles = Rangok

community-settings-page-bans = Kitiltások

community-settings-page-audit = Auditnapló

community-settings-section-identity = Ikon és név
    .keys = ikon avatar logó kép név cím átnevezés icon name

community-settings-section-banner = Szalagkép
    .keys = szalagkép borító fejléc grafika háttér kép banner

community-settings-section-description = Leírás
    .keys = leírás rólunk bemutatkozás összefoglaló description

community-settings-section-system-messages = Rendszerüzenetek
    .keys = rendszerüzenetek csatlakozás kilépés csatlakozott kilépett üdvözlés csatorna

community-settings-section-landing-channel = Nyitócsatorna
    .keys = nyitócsatorna első kezdés új tagok szabályok üdvözlés ellenőrzés captcha beavatás

community-settings-section-relay-list = Tároló relék
    .keys = relék szerverek tárolás hálózat nostr

community-settings-section-voice-relays = Hangrelék
    .keys = hangrelék iroh hívások hang

community-settings-section-ban-list = Kitiltott tagok
    .keys = kitiltások kitiltott feloldás letiltott eltávolított

community-settings-section-audit-list = Auditnapló
    .keys = audit napló előzmények változások műveletek ki mikor nyilvántartás

community-settings-relay-invalid = Ez nem relécím.

community-settings-relay-scheme = Használj wss://-t, vagy ws://-t .onion és .i2p címekhez.

community-settings-relay-listed = Ez a relé már szerepel a listán.

community-settings-voice-relay-scheme = A hangrelé https:// címmel rendelkezik.

community-settings-voice-relays-max = { $count ->
    [one] Legfeljebb { $count } hangrelé.
   *[other] Legfeljebb { $count } hangrelé.
}

community-settings-new = Új

community-settings-add-banner = Szalagkép hozzáadása

community-settings-no-banner = Nincs szalagkép

community-settings-change-icon = Ikon módosítása

community-settings-change-banner = Szalagkép módosítása

community-settings-remove = Eltávolítás

community-settings-remove-banner = Szalagkép eltávolítása

community-settings-name = Közösség neve

community-settings-icon-hint = Az ikon a sávban és minden meghívó mellett látszik. A négyzet alakú képek vágódnak a legjobban.

community-settings-description-hint = Miről szól ez a közösség

community-settings-system-messages = Csatlakozási és kilépési üzenetek

community-settings-system-messages-hint = Privát csatornában csak azok a tagok látják, akik olvashatják.

community-settings-landing = Hol kezdenek az új tagok

community-settings-landing-hint = Csatlakozás után ez nyílik meg először, amíg másik csatornát nem választanak.

community-settings-landing-first = Az első csatorna, amit olvashatnak

community-settings-system-messages-off = Ki

community-settings-auth-tip = Mit jelent az AUTH

community-settings-add = Hozzáadás

community-settings-no-relays = Ehhez a közösséghez nincs rögzített relé.

community-settings-iroh-relays = Az iroh nyilvános reléit használja, amelyeket az n0 üzemeltet.

community-settings-learn-more = Tudj meg többet

community-settings-relays-lede = A közösség minden üzenete, csatornája és taglistája ezeken a réléken él, végpontok közti titkosítással.

community-settings-relays-hint = Az új relét ellenőrizzük, és megkapja a közösség teljes előzményét, mielőtt bárki átköltözik, a régi relék pedig megmondják a tagoknak, hová mentek a többiek.

community-settings-relay-auth = Auth

community-settings-voice-relays-lede = A hangcsatornák ezeken a réléken át kapcsolódnak, végpontok közti titkosítással. Minden relé látja, honnan csatlakoznak a hívók.

community-settings-no-matches = Nincs találat.

community-settings-no-bans = Senki sincs kitiltva ebből a közösségből.

community-settings-select-all = Összes kijelölése ({ $count })

community-settings-deselect-all = Kijelölés törlése ({ $count })

community-settings-select-matches = Találatok kijelölése ({ $count })

community-settings-deselect-matches = Találatok kijelölésének törlése ({ $count })

community-settings-bans-lede = A kitiltott tag mindenhol el van némítva ebben a közösségben, és a feloldásáig nem csatlakozhat újra.

community-settings-bans-count = { $count } / { $max }

community-settings-unban-all = Összes feloldása

community-settings-unban = { $count } feloldása

community-settings-unbanning = { $count } feloldása...

community-settings-selected = { $count ->
    [one] { $count } tag kijelölve
   *[other] { $count } tag kijelölve
}

community-settings-clear = Törlés

community-settings-audit-reading = A közösség előzményeinek olvasása…

community-settings-audit-empty = Itt még nem történt semmi.

community-settings-show-more = Több megjelenítése

community-settings-audit-compacted = Egy olyan kulcsforgatás előtti előzmények egy része, amelyet ez az eszköz nem élt át, nem olvasható vissza.

community-settings-sync-report = Szinkronjelentés

community-settings-refresh = Frissítés

community-settings-audit-lede = A közösség minden módosítása, aláírva attól, aki végezte.

community-settings-saving-progress = Mentés { $percent }%

community-settings-saving = Mentés...

community-settings-save-before-closing = Bezárás előtt mentsd vagy told vissza a módosításokat

community-settings-unsaved = Nem mentett módosításaid vannak

community-settings-reset = Visszaállítás

community-settings-save = Módosítások mentése

community-settings-unnamed = Közösség

community-settings-report-reading = A vezérlősík olvasása…

community-settings-report-flagged = Érdemes megnézni

community-settings-report-full = Teljes jelentés

community-settings-report-lede = Így látja ez az eszköz a közösséget. Csak verziók és rövid azonosítók, megosztható.

community-settings-report-close = Bezárás

community-settings-report-copy = Jelentés másolása

community-settings-not-deleted = Nem törölve

community-settings-not-deleted-text = A név nem egyezett, ezért semmi sem változott.

community-settings-delete-failed = A törlés nem sikerült

community-settings-leave-failed = A kilépés nem sikerült

community-settings-auth-title = Ez a relé AUTH-ot használ

community-settings-auth-text = Az AUTH relék minden alkalmazástól elvárják, hogy a Nostr-kulcsával jelentkezzen be. A Vector te nevedben jelentkezik be, így a relé minden csatlakozáskor összekapcsolhatja az npub-odat ezzel a közösséggel. AUTH nélkül a relé a közösséget csak a Concord névtelen kulcsain át látja.

    A gyorsabb kapcsolatokhoz és több adatvédelemhez használj AUTH nélküli reléket.

community-settings-relays-max = Legfeljebb { $max } relé.

community-settings-relays-checking = Az új relék ellenőrzése

community-settings-relay-refused = Ez a relé nem tudja tárolni a közösséget

community-settings-relay-cant-hold = A(z) { $relay } nem tudja tárolni ezt a közösséget.

community-settings-move-title = A közösség költözése előtt

community-settings-move-text = { $cautions }<br><br>Mégis költözöl?

community-settings-move-anyway = Költözés mindenképp

community-settings-moving = Költözés új relékre

community-settings-moved = Mindenki követni fogja a közösséget az új relékre

community-settings-moved-gaps = Átköltözött, néhány hiánnyal

community-settings-unban-failed = A feloldás nem sikerült

community-settings-report-copied = Szinkronjelentés másolva

community-settings-report-unread = A jelentést nem sikerült elolvasni.

community-settings-audit-unread = Az auditnaplót nem sikerült elolvasni.

community-settings-caution-throttled = A(z) { $relays } lelassított egy rövid tesztesemény-sorozatot. A sebességkorlátozott relén lévő közösség posztokat veszíthet, és kicsúszhat a szinkronból, ha nagy a forgalom.

community-settings-caution-tor = { $count ->
    [one] A(z) { $relays } csak Tor-on át érhető el. A Vectort Standard vagy I2P hálózaton használó tagok nem érik el.
   *[other] A(z) { $relays } csak Tor-on át érhető el. A Vectort Standard vagy I2P hálózaton használó tagok nem érik el őket.
}

community-settings-caution-tor-last = { $count ->
    [one] A(z) { $relays } csak Tor-on át érhető el. A Vectort Standard vagy I2P hálózaton használó tagok nem érik el, és más relé híján elveszítenék ezt a közösséget.
   *[other] A(z) { $relays } csak Tor-on át érhető el. A Vectort Standard vagy I2P hálózaton használó tagok nem érik el őket, és más relé híján elveszítenék ezt a közösséget.
}

community-settings-caution-i2p = { $count ->
    [one] A(z) { $relays } csak I2P-n át érhető el. A Vectort Standard vagy Tor hálózaton használó tagok nem érik el.
   *[other] A(z) { $relays } csak I2P-n át érhető el. A Vectort Standard vagy Tor hálózaton használó tagok nem érik el őket.
}

community-settings-caution-i2p-last = { $count ->
    [one] A(z) { $relays } csak I2P-n át érhető el. A Vectort Standard vagy Tor hálózaton használó tagok nem érik el, és más relé híján elveszítenék ezt a közösséget.
   *[other] A(z) { $relays } csak I2P-n át érhető el. A Vectort Standard vagy Tor hálózaton használó tagok nem érik el őket, és más relé híján elveszítenék ezt a közösséget.
}

community-art-upload-stopped = A feltöltés leállt

community-art-icon-failed = Nem sikerült frissíteni az ikont

community-art-pick-icon = Közösségi ikon kiválasztása

community-art-pick-image = Kép kiválasztása

community-art-unreadable = Ezt a képet nem sikerült beolvasni
