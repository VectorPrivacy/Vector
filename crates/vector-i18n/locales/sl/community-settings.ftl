### sl: machine-drafted, awaiting review by native speakers.

community-settings-page-overview = Pregled

community-settings-page-relays = Releji

community-settings-page-roles = Vloge

community-settings-page-bans = Izobčenja

community-settings-page-audit = Dnevnik dejanj

community-settings-section-identity = Ikona in ime
    .keys = ikona avatar logotip slika podoba ime naslov preimenuj

community-settings-section-banner = Pasica
    .keys = pasica naslovnica glava ozadje slika banner

community-settings-section-description = Opis
    .keys = opis o skupnosti povzetek predstavitev

community-settings-section-system-messages = Sistemska sporočila
    .keys = sistemska sporočila pridružitev odhod prihod dobrodošlica kanal

community-settings-section-landing-channel = Začetni kanal
    .keys = začetni kanal prvi novi člani pravila dobrodošlica preverjanje captcha uvajanje

community-settings-section-relay-list = Gostujoči releji
    .keys = releji rele strežniki gostovanje omrežje nostr relay

community-settings-section-voice-relays = Glasovni releji
    .keys = glasovni releji iroh klici zvok relay

community-settings-section-ban-list = Izobčeni člani
    .keys = izobčenje izobčeni prepoved blokirani odstranjeni ban preklic

community-settings-section-audit-list = Dnevnik dejanj
    .keys = dnevnik dejanj zgodovina spremembe dejanja kdo kdaj zapis revizija

community-settings-relay-invalid = To ni naslov releja.

community-settings-relay-scheme = Uporabi wss://, za naslove .onion in .i2p pa ws://.

community-settings-relay-listed = Ta rele je že na seznamu.

community-settings-voice-relay-scheme = Glasovni rele mora imeti naslov https://.

community-settings-voice-relays-max = { $count ->
    [one] Največ { $count } glasovni rele.
    [two] Največ { $count } glasovna releja.
    [few] Največ { $count } glasovni releji.
   *[other] Največ { $count } glasovnih relejev.
}

community-settings-new = Novo

community-settings-add-banner = Dodaj pasico

community-settings-no-banner = Brez pasice

community-settings-change-icon = Spremeni ikono

community-settings-change-banner = Spremeni pasico

community-settings-remove = Odstrani

community-settings-remove-banner = Odstrani pasico

community-settings-name = Ime skupnosti

community-settings-icon-hint = Ikona je prikazana v stranski vrstici in ob vsakem povabilu. Najbolje se obnesejo kvadratne slike.

community-settings-description-hint = O čem je ta skupnost

community-settings-system-messages = Sporočila o prihodih in odhodih

community-settings-system-messages-hint = V zasebnem kanalu jih vidijo samo člani, ki ga lahko berejo.

community-settings-landing = Kje začnejo novi člani

community-settings-landing-hint = Po pridružitvi se najprej odpre ta kanal, dokler ne izberejo drugega.

community-settings-landing-first = Prvi kanal, ki ga lahko berejo

community-settings-system-messages-off = Izklopljeno

community-settings-auth-tip = Kaj pomeni AUTH

community-settings-add = Dodaj

community-settings-no-relays = Za to skupnost ni zabeleženih relejev.

community-settings-iroh-relays = Uporabljajo se javni releji iroh, ki jih upravlja n0.

community-settings-learn-more = Več o tem

community-settings-relays-lede = Vsa sporočila, kanali in seznami članov te skupnosti so shranjeni na teh relejih, šifrirani od konca do konca.

community-settings-relays-hint = Nov rele se preveri in dobi celotno zgodovino skupnosti, preden kdo preklopi nanj, stari releji pa članom sporočijo, kam so vsi odšli.

community-settings-relay-auth = Auth

community-settings-voice-relays-lede = Glasovni kanali se povezujejo prek teh relejev, šifrirano od konca do konca. Vsak rele vidi, od kod se povezujejo klicatelji.

community-settings-no-matches = Ni zadetkov.

community-settings-no-bans = V tej skupnosti ni nihče izobčen.

community-settings-select-all = Izberi vse ({ $count })

community-settings-deselect-all = Počisti celoten izbor ({ $count })

community-settings-select-matches = Izberi zadetke ({ $count })

community-settings-deselect-matches = Počisti izbor zadetkov ({ $count })

community-settings-bans-lede = Izobčen član v tej skupnosti nikjer ne more pisati in se ne more znova pridružiti, dokler izobčenje ni preklicano.

community-settings-bans-count = { $count } od { $max }

community-settings-unban-all = Prekliči vsa izobčenja

community-settings-unban = Prekliči izobčenja ({ $count })

community-settings-unbanning = Preklicevanje izobčenj ({ $count }) ...

community-settings-selected = { $count ->
    [one] { $count } član izbran
    [two] { $count } člana izbrana
    [few] { $count } člani izbrani
   *[other] { $count } članov izbranih
}

community-settings-clear = Počisti

community-settings-audit-reading = Branje zgodovine te skupnosti …

community-settings-audit-empty = Tu se še ni nič zgodilo.

community-settings-show-more = Pokaži več

community-settings-audit-compacted = Dela zgodovine izpred zamenjave ključev, pri kateri ta naprava ni sodelovala, ni mogoče prebrati.

community-settings-sync-report = Poročilo o sinhronizaciji

community-settings-refresh = Osveži

community-settings-audit-lede = Vse spremembe te skupnosti s podpisom avtorja.

community-settings-saving-progress = Shranjevanje { $percent } %

community-settings-saving = Shranjevanje ...

community-settings-save-before-closing = Pred zapiranjem shrani ali ponastavi spremembe

community-settings-unsaved = Imaš neshranjene spremembe

community-settings-reset = Ponastavi

community-settings-save = Shrani spremembe

community-settings-unnamed = Skupnost

community-settings-report-reading = Branje nadzornih podatkov …

community-settings-report-flagged = Vredno ogleda

community-settings-report-full = Celotno poročilo

community-settings-report-lede = Kako ta naprava bere skupnost. Vsebuje samo različice in kratke ID-je, zato ga lahko varno deliš.

community-settings-report-close = Zapri

community-settings-report-copy = Kopiraj poročilo

community-settings-not-deleted = Ni izbrisano

community-settings-not-deleted-text = Ime se ni ujemalo, zato ni bilo nič spremenjeno.

community-settings-delete-failed = Brisanje ni uspelo

community-settings-leave-failed = Odhod ni uspel

community-settings-auth-title = Ta rele uporablja AUTH

community-settings-auth-text = Releji AUTH od vsake aplikacije zahtevajo prijavo z njenim ključem Nostr. Vector se prijavi v tvojem imenu, zato lahko rele ob vsaki povezavi tvoj npub poveže s to skupnostjo. Brez AUTH rele vidi to skupnost samo prek anonimnih ključev Concord. Za hitrejše povezave in več zasebnosti uporabljaj releje brez AUTH.

community-settings-relays-max = Največje število relejev: { $max }.

community-settings-relays-checking = Preverjanje novih relejev

community-settings-relay-refused = Ta rele ne more gostiti skupnosti

community-settings-relay-cant-hold = { $relay } ne more gostiti te skupnosti.

community-settings-move-title = Preden se skupnost preseli

community-settings-move-text = { $cautions }<br><br>Želiš vseeno nadaljevati?

community-settings-move-anyway = Vseeno preseli

community-settings-moving = Selitev na nove releje

community-settings-moved = Vsi bodo skupnosti sledili na nove releje

community-settings-moved-gaps = Preseljeno, z nekaj vrzelmi

community-settings-unban-failed = Preklic izobčenja ni uspel

community-settings-report-copied = Poročilo o sinhronizaciji kopirano

community-settings-report-unread = Poročila ni bilo mogoče prebrati.

community-settings-audit-unread = Dnevnika dejanj ni bilo mogoče prebrati.

community-settings-caution-throttled = { $relays }: kratek niz preizkusnih dogodkov je bil upočasnjen. Skupnost na releju z omejitvijo hitrosti lahko ob večji gneči izgublja objave in sinhronizacijo.

community-settings-caution-tor = { $count ->
    [one] { $relays }: dosegljivo samo prek Tora. Člani, ki uporabljajo Vector prek standardne povezave ali I2P, tega releja ne bodo dosegli.
    [two] { $relays }: dosegljivo samo prek Tora. Člani, ki uporabljajo Vector prek standardne povezave ali I2P, teh relejev ne bodo dosegli.
    [few] { $relays }: dosegljivo samo prek Tora. Člani, ki uporabljajo Vector prek standardne povezave ali I2P, teh relejev ne bodo dosegli.
   *[other] { $relays }: dosegljivo samo prek Tora. Člani, ki uporabljajo Vector prek standardne povezave ali I2P, teh relejev ne bodo dosegli.
}

community-settings-caution-tor-last = { $count ->
    [one] { $relays }: dosegljivo samo prek Tora. Člani, ki uporabljajo Vector prek standardne povezave ali I2P, tega releja ne bodo dosegli in bi brez drugih relejev izgubili to skupnost.
    [two] { $relays }: dosegljivo samo prek Tora. Člani, ki uporabljajo Vector prek standardne povezave ali I2P, teh relejev ne bodo dosegli in bi brez drugih relejev izgubili to skupnost.
    [few] { $relays }: dosegljivo samo prek Tora. Člani, ki uporabljajo Vector prek standardne povezave ali I2P, teh relejev ne bodo dosegli in bi brez drugih relejev izgubili to skupnost.
   *[other] { $relays }: dosegljivo samo prek Tora. Člani, ki uporabljajo Vector prek standardne povezave ali I2P, teh relejev ne bodo dosegli in bi brez drugih relejev izgubili to skupnost.
}

community-settings-caution-i2p = { $count ->
    [one] { $relays }: dosegljivo samo prek I2P. Člani, ki uporabljajo Vector prek standardne povezave ali Tora, tega releja ne bodo dosegli.
    [two] { $relays }: dosegljivo samo prek I2P. Člani, ki uporabljajo Vector prek standardne povezave ali Tora, teh relejev ne bodo dosegli.
    [few] { $relays }: dosegljivo samo prek I2P. Člani, ki uporabljajo Vector prek standardne povezave ali Tora, teh relejev ne bodo dosegli.
   *[other] { $relays }: dosegljivo samo prek I2P. Člani, ki uporabljajo Vector prek standardne povezave ali Tora, teh relejev ne bodo dosegli.
}

community-settings-caution-i2p-last = { $count ->
    [one] { $relays }: dosegljivo samo prek I2P. Člani, ki uporabljajo Vector prek standardne povezave ali Tora, tega releja ne bodo dosegli in bi brez drugih relejev izgubili to skupnost.
    [two] { $relays }: dosegljivo samo prek I2P. Člani, ki uporabljajo Vector prek standardne povezave ali Tora, teh relejev ne bodo dosegli in bi brez drugih relejev izgubili to skupnost.
    [few] { $relays }: dosegljivo samo prek I2P. Člani, ki uporabljajo Vector prek standardne povezave ali Tora, teh relejev ne bodo dosegli in bi brez drugih relejev izgubili to skupnost.
   *[other] { $relays }: dosegljivo samo prek I2P. Člani, ki uporabljajo Vector prek standardne povezave ali Tora, teh relejev ne bodo dosegli in bi brez drugih relejev izgubili to skupnost.
}

community-art-upload-stopped = Nalaganje se je ustavilo

community-art-icon-failed = Ikone ni bilo mogoče posodobiti

community-art-pick-icon = Izberi ikono skupnosti

community-art-pick-image = Izberi sliko

community-art-unreadable = Te slike ni bilo mogoče prebrati
