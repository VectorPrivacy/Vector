### hu: machine-drafted, awaiting review by native speakers.

community-settings-page-overview = Áttekintés

community-settings-page-relays = Relék

community-settings-page-roles = Rangok

community-settings-page-bans = Kitiltások

community-settings-page-audit = Eseménynapló

community-settings-section-identity = Ikon és név
    .keys = ikon avatar logó kép név cím átnevezés

community-settings-section-banner = Szalagkép
    .keys = szalagkép borító fejléc háttér kép banner

community-settings-section-description = Leírás
    .keys = leírás bemutatkozás összefoglaló miről szól

community-settings-section-system-messages = Rendszerüzenetek
    .keys = rendszerüzenetek belépés kilépés csatlakozás üdvözlés csatorna

community-settings-section-landing-channel = Kezdőcsatorna
    .keys = kezdőcsatorna első új tagok szabályok üdvözlés ellenőrzés captcha

community-settings-section-relay-list = Tárhelyrelék
    .keys = relék szerverek tárhely hálózat nostr

community-settings-section-voice-relays = Hangrelék
    .keys = hangrelék iroh hívások hang

community-settings-section-ban-list = Kitiltott tagok
    .keys = kitiltások kitiltott ban feloldás letiltott eltávolított

community-settings-section-audit-list = Eseménynapló
    .keys = eseménynapló audit log előzmények változások ki mikor

community-settings-relay-invalid = Ez nem relécím.

community-settings-relay-scheme = wss:// címet adj meg, .onion vagy .i2p esetén ws:// címet.

community-settings-relay-listed = Ez a relé már szerepel a listán.

community-settings-voice-relay-scheme = A hangrelé címe https:// előtaggal kezdődik.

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

community-settings-icon-hint = Az ikon az oldalsávon és minden meghívó mellett látszik. A négyzetes képek mutatnak a legjobban.

community-settings-description-hint = Miről szól ez a közösség?

community-settings-system-messages = Belépési és kilépési üzenetek

community-settings-system-messages-hint = Privát csatornában csak azok a tagok látják, akik olvashatják.

community-settings-landing = Hol kezdenek az új tagok?

community-settings-landing-hint = Belépés után ez nyílik meg először, amíg másik csatornát nem választanak.

community-settings-landing-first = Az első csatorna, amelyet olvashatnak

community-settings-system-messages-off = Ki

community-settings-auth-tip = Mit jelent az AUTH?

community-settings-add = Hozzáadás

community-settings-no-relays = Ehhez a közösséghez nincs feljegyzett relé.

community-settings-iroh-relays = Az iroh nyilvános reléit használja, amelyeket az n0 üzemeltet.

community-settings-learn-more = További információ

community-settings-relays-lede = A közösség összes üzenete, csatornája és taglistája ezeken a reléken van, végpontok közötti titkosítással.

community-settings-relays-hint = Az új relét ellenőrizzük, és a közösség teljes előzményét átmásoljuk rá, mielőtt bárki átköltözne. A régi relék pedig megmondják a tagoknak, hová költöztek a többiek.

community-settings-relay-auth = Auth

community-settings-voice-relays-lede = A hangcsatornák ezeken a reléken át csatlakoznak, végpontok közötti titkosítással. A relék látják, honnan csatlakoznak a hívók.

community-settings-no-matches = Nincs találat.

community-settings-no-bans = Ebből a közösségből senki sincs kitiltva.

community-settings-select-all = Összes kijelölése ({ $count })

community-settings-deselect-all = Kijelölés törlése ({ $count })

community-settings-select-matches = Találatok kijelölése ({ $count })

community-settings-deselect-matches = Találatok kijelölésének törlése ({ $count })

community-settings-bans-lede = A kitiltott tagok sehol sem írhatnak a közösségben, és amíg fel nem oldod a kitiltásukat, vissza sem léphetnek.

community-settings-bans-count = { $count } / { $max }

community-settings-unban-all = Összes kitiltás feloldása

community-settings-unban = Kitiltások feloldása ({ $count })

community-settings-unbanning = Kitiltások feloldása ({ $count })...

community-settings-selected = { $count ->
    [one] { $count } tag kijelölve
   *[other] { $count } tag kijelölve
}

community-settings-clear = Törlés

community-settings-audit-reading = A közösség előzményeinek beolvasása…

community-settings-audit-empty = Itt még nem történt semmi.

community-settings-show-more = Több megjelenítése

community-settings-audit-compacted = Az előzmények egy része nem olvasható vissza, mert ez az eszköz nem volt jelen egy korábbi kulcscserénél.

community-settings-sync-report = Szinkronizálási jelentés

community-settings-refresh = Frissítés

community-settings-audit-lede = A közösség összes módosítása, annak aláírásával, aki végezte.

community-settings-saving-progress = Mentés { $percent }%

community-settings-saving = Mentés...

community-settings-save-before-closing = Bezárás előtt mentsd vagy vond vissza a módosításokat

community-settings-unsaved = Nem mentett módosításaid vannak

community-settings-reset = Visszaállítás

community-settings-save = Módosítások mentése

community-settings-unnamed = Közösség

community-settings-report-reading = Vezérlőadatok beolvasása…

community-settings-report-flagged = Érdemes megnézni

community-settings-report-full = Teljes jelentés

community-settings-report-lede = Így látja ez az eszköz a közösséget. Csak verziószámok és rövid azonosítók vannak benne, nyugodtan megoszthatod.

community-settings-report-close = Bezárás

community-settings-report-copy = Jelentés másolása

community-settings-not-deleted = Nem lett törölve

community-settings-not-deleted-text = A név nem egyezik, ezért semmi sem változott.

community-settings-delete-failed = Nem sikerült törölni

community-settings-leave-failed = Nem sikerült kilépni

community-settings-auth-title = Ez a relé AUTH-ot használ

community-settings-auth-text = Az AUTH-ot használó relék minden alkalmazástól azt kérik, hogy a Nostr-kulcsával jelentkezzen be. A Vector a te nevedben jelentkezik be, így a relé minden csatlakozáskor össze tudja kapcsolni az npubodat ezzel a közösséggel. AUTH nélkül a relé csak a Concord névtelen kulcsait látja.

    A gyorsabb kapcsolatokhoz és több adatvédelemhez használj AUTH nélküli reléket.

community-settings-relays-max = Legfeljebb { $max } relé adható meg.

community-settings-relays-checking = Az új relék ellenőrzése

community-settings-relay-refused = Ez a relé nem alkalmas a közösség tárolására

community-settings-relay-cant-hold = Nem tudja tárolni ezt a közösséget: { $relay }.

community-settings-move-title = Mielőtt átköltözne a közösség

community-settings-move-text = { $cautions }<br><br>Így is átköltözteted?

community-settings-move-anyway = Költöztetés mindenképp

community-settings-moving = Költözés az új relékre

community-settings-moved = Mindenki követi majd a közösséget az új relékre

community-settings-moved-gaps = Kész a költözés, de van, ami kimaradt

community-settings-unban-failed = Nem sikerült feloldani a kitiltást

community-settings-report-copied = Szinkronizálási jelentés másolva

community-settings-report-unread = Nem sikerült beolvasni a jelentést.

community-settings-audit-unread = Nem sikerült beolvasni az eseménynaplót.

community-settings-caution-throttled = Már egy rövid tesztnél is lelassított: { $relays }. A sebességkorlátozó relék nagy forgalomnál üzeneteket veszíthetnek, és a közösség kieshet a szinkronból.

community-settings-caution-tor = { $count ->
    [one] Csak Toron át érhető el: { $relays }. Azok a tagok, akik a Vectort normál módban vagy I2P-n át használják, nem érik el.
   *[other] Csak Toron át érhetők el: { $relays }. Azok a tagok, akik a Vectort normál módban vagy I2P-n át használják, nem érik el őket.
}

community-settings-caution-tor-last = { $count ->
    [one] Csak Toron át érhető el: { $relays }. Azok a tagok, akik a Vectort normál módban vagy I2P-n át használják, nem érik el, és mivel nem marad másik relé, elveszítenék ezt a közösséget.
   *[other] Csak Toron át érhetők el: { $relays }. Azok a tagok, akik a Vectort normál módban vagy I2P-n át használják, nem érik el őket, és mivel nem marad másik relé, elveszítenék ezt a közösséget.
}

community-settings-caution-i2p = { $count ->
    [one] Csak I2P-n át érhető el: { $relays }. Azok a tagok, akik a Vectort normál módban vagy Toron át használják, nem érik el.
   *[other] Csak I2P-n át érhetők el: { $relays }. Azok a tagok, akik a Vectort normál módban vagy Toron át használják, nem érik el őket.
}

community-settings-caution-i2p-last = { $count ->
    [one] Csak I2P-n át érhető el: { $relays }. Azok a tagok, akik a Vectort normál módban vagy Toron át használják, nem érik el, és mivel nem marad másik relé, elveszítenék ezt a közösséget.
   *[other] Csak I2P-n át érhetők el: { $relays }. Azok a tagok, akik a Vectort normál módban vagy Toron át használják, nem érik el őket, és mivel nem marad másik relé, elveszítenék ezt a közösséget.
}

community-art-upload-stopped = A feltöltés leállt

community-art-icon-failed = Nem sikerült frissíteni az ikont

community-art-pick-icon = Közösség ikonjának kiválasztása

community-art-pick-image = Kép kiválasztása

community-art-unreadable = Ezt a képet nem sikerült beolvasni
