### sr-Latn: machine-drafted, awaiting review by native speakers.

community-settings-page-overview = Pregled

community-settings-page-relays = Releji

community-settings-page-roles = Uloge

community-settings-page-bans = Banovi

community-settings-page-audit = Dnevnik aktivnosti

community-settings-section-identity = Ikonica i naziv
    .keys = ikonica ikona avatar logo slika naziv ime preimenuj

community-settings-section-banner = Baner
    .keys = baner naslovna slika zaglavlje pozadina

community-settings-section-description = Opis
    .keys = opis o zajednici bio sažetak

community-settings-section-system-messages = Sistemske poruke
    .keys = sistemske poruke dolazak odlazak pridruživanje napuštanje dobrodošlica kanal

community-settings-section-landing-channel = Početni kanal
    .keys = početni kanal prvi novi članovi pravila dobrodošlica verifikacija captcha

community-settings-section-relay-list = Releji zajednice
    .keys = releji serveri hosting mreža nostr relay

community-settings-section-voice-relays = Glasovni releji
    .keys = glasovni releji iroh pozivi zvuk

community-settings-section-ban-list = Banovani članovi
    .keys = ban banovi banovani odbanuj blokirani uklonjeni

community-settings-section-audit-list = Dnevnik aktivnosti
    .keys = dnevnik aktivnosti istorija izmene radnje ko kada zapisnik audit log

community-settings-relay-invalid = To nije adresa releja.

community-settings-relay-scheme = Koristi wss://, a za .onion ili .i2p adrese ws://.

community-settings-relay-listed = Taj relej je već na listi.

community-settings-voice-relay-scheme = Adresa glasovnog releja počinje sa https://.

community-settings-voice-relays-max = { $count ->
    [one] Najviše { $count } glasovni relej.
    [few] Najviše { $count } glasovna releja.
   *[other] Najviše { $count } glasovnih releja.
}

community-settings-new = Novo

community-settings-add-banner = Dodaj baner

community-settings-no-banner = Nema banera

community-settings-change-icon = Promeni ikonicu

community-settings-change-banner = Promeni baner

community-settings-remove = Ukloni

community-settings-remove-banner = Ukloni baner

community-settings-name = Naziv zajednice

community-settings-icon-hint = Ikonica se vidi na traci zajednica i uz svaku pozivnicu. Najbolje izgledaju kvadratne slike.

community-settings-description-hint = O čemu je ova zajednica

community-settings-system-messages = Poruke o dolasku i odlasku

community-settings-system-messages-hint = U privatnom kanalu vide ih samo članovi koji mogu da ga čitaju.

community-settings-landing = Gde novi članovi počinju

community-settings-landing-hint = Ovaj kanal se prvi otvara posle pridruživanja, dok član ne izabere drugi.

community-settings-landing-first = Prvi kanal koji mogu da čitaju

community-settings-system-messages-off = Isključeno

community-settings-auth-tip = Šta znači AUTH

community-settings-add = Dodaj

community-settings-no-relays = Za ovu zajednicu nije zabeležen nijedan relej.

community-settings-iroh-relays = Koriste se javni iroh releji koje održava n0.

community-settings-learn-more = Saznaj više

community-settings-relays-lede = Sve poruke, kanali i liste članova ove zajednice nalaze se na ovim relejima, šifrovani od kraja do kraja.

community-settings-relays-hint = Novi relej se prvo proveri i dobije celu istoriju zajednice, a tek onda se prelazi na njega. Stari releji javljaju članovima kuda su svi otišli.

community-settings-relay-auth = AUTH

community-settings-voice-relays-lede = Glasovni kanali se povezuju preko ovih releja, šifrovano od kraja do kraja. Svaki relej vidi odakle se učesnici javljaju.

community-settings-no-matches = Nema rezultata.

community-settings-no-bans = U ovoj zajednici niko nije banovan.

community-settings-select-all = Izaberi sve ({ $count })

community-settings-deselect-all = Poništi izbor svih ({ $count })

community-settings-select-matches = Izaberi rezultate ({ $count })

community-settings-deselect-matches = Poništi izbor rezultata ({ $count })

community-settings-bans-lede = Banovani član ne može da piše nigde u ovoj zajednici, niti da joj se ponovo pridruži dok mu se ban ne skine.

community-settings-bans-count = { $count } od { $max }

community-settings-unban-all = Odbanuj sve

community-settings-unban = Odbanuj ({ $count })

community-settings-unbanning = Skidanje banova ({ $count })...

community-settings-selected = { $count ->
    [one] Izabran { $count } član
    [few] Izabrana { $count } člana
   *[other] Izabrano { $count } članova
}

community-settings-clear = Poništi izbor

community-settings-audit-reading = Čitanje istorije zajednice…

community-settings-audit-empty = Ovde se još ništa nije desilo.

community-settings-show-more = Prikaži još

community-settings-audit-compacted = Ovaj uređaj nije ispratio jednu od zamena ključeva, pa deo starije istorije ne može da se pročita.

community-settings-sync-report = Izveštaj o sinhronizaciji

community-settings-refresh = Osveži

community-settings-audit-lede = Svaka izmena ove zajednice, sa potpisom onoga ko ju je napravio.

community-settings-saving-progress = Čuvanje { $percent }%

community-settings-saving = Čuvanje...

community-settings-save-before-closing = Sačuvaj ili poništi izmene pre zatvaranja

community-settings-unsaved = Imaš nesačuvane izmene

community-settings-reset = Poništi

community-settings-save = Sačuvaj izmene

community-settings-unnamed = Zajednica

community-settings-report-reading = Čitanje kontrolnih podataka…

community-settings-report-flagged = Vredi pogledati

community-settings-report-full = Ceo izveštaj

community-settings-report-lede = Kako ovaj uređaj vidi zajednicu. Sadrži samo verzije i kratke ID-ove, pa slobodno možeš da ga podeliš.

community-settings-report-close = Zatvori

community-settings-report-copy = Kopiraj izveštaj

community-settings-not-deleted = Nije obrisano

community-settings-not-deleted-text = Naziv se ne poklapa, pa ništa nije promenjeno.

community-settings-delete-failed = Brisanje nije uspelo

community-settings-leave-failed = Napuštanje nije uspelo

community-settings-auth-title = Ovaj relej koristi AUTH

community-settings-auth-text = AUTH releji traže da se svaka aplikacija prijavi svojim Nostr ključem. Vector se prijavljuje u tvoje ime, pa relej pri svakom povezivanju može da poveže tvoj npub sa ovom zajednicom. Bez AUTH prijave relej ovu zajednicu vidi samo preko anonimnih ključeva protokola Concord. Za brže povezivanje i više privatnosti koristi releje bez AUTH prijave.

community-settings-relays-max = Najviše releja: { $max }.

community-settings-relays-checking = Provera novih releja

community-settings-relay-refused = Ovaj relej ne može da primi zajednicu

community-settings-relay-cant-hold = { $relay } ne može da primi ovu zajednicu.

community-settings-move-title = Pre premeštanja zajednice

community-settings-move-text = { $cautions }<br><br>Svejedno premestiti?

community-settings-move-anyway = Svejedno premesti

community-settings-moving = Prelazak na nove releje

community-settings-moved = Svi prelaze na nove releje zajedno sa zajednicom

community-settings-moved-gaps = Premešteno, ali ponešto nedostaje

community-settings-unban-failed = Skidanje bana nije uspelo

community-settings-report-copied = Izveštaj o sinhronizaciji je kopiran

community-settings-report-unread = Izveštaj ne može da se pročita.

community-settings-audit-unread = Dnevnik aktivnosti ne može da se pročita.

community-settings-caution-throttled = Usporavanje već pri kratkom nizu probnih poruka: { $relays }. Kad relej ograničava broj zahteva, u gužvi objave mogu da se izgube, a zajednica da ispadne iz sinhronizacije.

community-settings-caution-tor = { $count ->
    [1] Relej { $relays } je dostupan samo preko Tor mreže. Članovi koji koriste Standardnu vezu ili I2P neće moći da mu pristupe.
    [one] Releji { $relays } su dostupni samo preko Tor mreže. Članovi koji koriste Standardnu vezu ili I2P neće moći da im pristupe.
    [few] Releji { $relays } su dostupni samo preko Tor mreže. Članovi koji koriste Standardnu vezu ili I2P neće moći da im pristupe.
   *[other] Releji { $relays } su dostupni samo preko Tor mreže. Članovi koji koriste Standardnu vezu ili I2P neće moći da im pristupe.
}

community-settings-caution-tor-last = { $count ->
    [1] Relej { $relays } je dostupan samo preko Tor mreže. Članovi koji koriste Standardnu vezu ili I2P neće moći da mu pristupe, a pošto drugih releja nema, izgubiće ovu zajednicu.
    [one] Releji { $relays } su dostupni samo preko Tor mreže. Članovi koji koriste Standardnu vezu ili I2P neće moći da im pristupe, a pošto drugih releja nema, izgubiće ovu zajednicu.
    [few] Releji { $relays } su dostupni samo preko Tor mreže. Članovi koji koriste Standardnu vezu ili I2P neće moći da im pristupe, a pošto drugih releja nema, izgubiće ovu zajednicu.
   *[other] Releji { $relays } su dostupni samo preko Tor mreže. Članovi koji koriste Standardnu vezu ili I2P neće moći da im pristupe, a pošto drugih releja nema, izgubiće ovu zajednicu.
}

community-settings-caution-i2p = { $count ->
    [1] Relej { $relays } je dostupan samo preko I2P mreže. Članovi koji koriste Standardnu vezu ili Tor neće moći da mu pristupe.
    [one] Releji { $relays } su dostupni samo preko I2P mreže. Članovi koji koriste Standardnu vezu ili Tor neće moći da im pristupe.
    [few] Releji { $relays } su dostupni samo preko I2P mreže. Članovi koji koriste Standardnu vezu ili Tor neće moći da im pristupe.
   *[other] Releji { $relays } su dostupni samo preko I2P mreže. Članovi koji koriste Standardnu vezu ili Tor neće moći da im pristupe.
}

community-settings-caution-i2p-last = { $count ->
    [1] Relej { $relays } je dostupan samo preko I2P mreže. Članovi koji koriste Standardnu vezu ili Tor neće moći da mu pristupe, a pošto drugih releja nema, izgubiće ovu zajednicu.
    [one] Releji { $relays } su dostupni samo preko I2P mreže. Članovi koji koriste Standardnu vezu ili Tor neće moći da im pristupe, a pošto drugih releja nema, izgubiće ovu zajednicu.
    [few] Releji { $relays } su dostupni samo preko I2P mreže. Članovi koji koriste Standardnu vezu ili Tor neće moći da im pristupe, a pošto drugih releja nema, izgubiće ovu zajednicu.
   *[other] Releji { $relays } su dostupni samo preko I2P mreže. Članovi koji koriste Standardnu vezu ili Tor neće moći da im pristupe, a pošto drugih releja nema, izgubiće ovu zajednicu.
}

community-art-upload-stopped = Otpremanje je prekinuto

community-art-icon-failed = Ikonica nije promenjena

community-art-pick-icon = Izaberi ikonicu zajednice

community-art-pick-image = Izaberi sliku

community-art-unreadable = Ta slika ne može da se pročita
