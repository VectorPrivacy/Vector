### bs: machine-drafted, awaiting review by native speakers.

community-settings-page-overview = Pregled

community-settings-page-relays = Releji

community-settings-page-roles = Uloge

community-settings-page-bans = Banovi

community-settings-page-audit = Dnevnik aktivnosti

community-settings-section-identity = Ikona i naziv
    .keys = ikona avatar logo slika naziv ime preimenuj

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
    .keys = dnevnik aktivnosti historija izmjene radnje ko kada zapisnik audit log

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

community-settings-change-icon = Promijeni ikonu

community-settings-change-banner = Promijeni baner

community-settings-remove = Ukloni

community-settings-remove-banner = Ukloni baner

community-settings-name = Naziv zajednice

community-settings-icon-hint = Ikona se prikazuje na traci sa strane i uz svaku pozivnicu. Najbolje izgledaju kvadratne slike.

community-settings-description-hint = O čemu je ova zajednica

community-settings-system-messages = Poruke o dolasku i odlasku

community-settings-system-messages-hint = U privatnom kanalu vide ih samo članovi koji ga mogu čitati.

community-settings-landing = Gdje novi članovi počinju

community-settings-landing-hint = Ovaj kanal se prvi otvara nakon pridruživanja, dok član ne odabere drugi.

community-settings-landing-first = Prvi kanal koji mogu čitati

community-settings-system-messages-off = Isključeno

community-settings-auth-tip = Šta znači AUTH

community-settings-add = Dodaj

community-settings-no-relays = Za ovu zajednicu nije zabilježen nijedan relej.

community-settings-iroh-relays = Koriste se javni iroh releji koje održava n0.

community-settings-learn-more = Saznaj više

community-settings-relays-lede = Sve poruke, kanali i liste članova ove zajednice nalaze se na ovim relejima, šifrirani s kraja na kraj.

community-settings-relays-hint = Novi relej se provjeri i dobije cijelu historiju zajednice prije nego što iko pređe na njega, a stari releji javljaju članovima kuda su svi otišli.

community-settings-relay-auth = Prijava

community-settings-voice-relays-lede = Glasovni kanali se povezuju preko ovih releja, šifrirano s kraja na kraj. Svaki relej vidi odakle se učesnici javljaju.

community-settings-no-matches = Nema rezultata.

community-settings-no-bans = U ovoj zajednici niko nije banovan.

community-settings-select-all = Odaberi sve ({ $count })

community-settings-deselect-all = Poništi odabir svih ({ $count })

community-settings-select-matches = Odaberi rezultate ({ $count })

community-settings-deselect-matches = Poništi odabir rezultata ({ $count })

community-settings-bans-lede = Banovani član ne može pisati nigdje u ovoj zajednici niti joj se ponovo pridružiti dok mu se ban ne skine.

community-settings-bans-count = { $count } od { $max }

community-settings-unban-all = Odbanuj sve

community-settings-unban = Odbanuj ({ $count })

community-settings-unbanning = Skidanje banova ({ $count })...

community-settings-selected = { $count ->
    [one] Odabran { $count } član
    [few] Odabrana { $count } člana
   *[other] Odabrano { $count } članova
}

community-settings-clear = Očisti

community-settings-audit-reading = Čitanje historije zajednice…

community-settings-audit-empty = Ovdje se još ništa nije desilo.

community-settings-show-more = Prikaži više

community-settings-audit-compacted = Dio historije prije zamjene ključeva koju ovaj uređaj nije ispratio ne može se pročitati.

community-settings-sync-report = Izvještaj o sinhronizaciji

community-settings-refresh = Osvježi

community-settings-audit-lede = Svaka izmjena ove zajednice, s potpisom onoga ko ju je napravio.

community-settings-saving-progress = Čuvanje { $percent }%

community-settings-saving = Čuvanje...

community-settings-save-before-closing = Sačuvaj ili poništi izmjene prije zatvaranja

community-settings-unsaved = Imaš nesačuvane izmjene

community-settings-reset = Poništi

community-settings-save = Sačuvaj izmjene

community-settings-unnamed = Zajednica

community-settings-report-reading = Čitanje kontrolnih podataka…

community-settings-report-flagged = Vrijedi pogledati

community-settings-report-full = Cijeli izvještaj

community-settings-report-lede = Kako ovaj uređaj vidi zajednicu. Sadrži samo verzije i kratke ID-ove, pa se može slobodno podijeliti.

community-settings-report-close = Zatvori

community-settings-report-copy = Kopiraj izvještaj

community-settings-not-deleted = Nije izbrisano

community-settings-not-deleted-text = Naziv se ne podudara, pa ništa nije promijenjeno.

community-settings-delete-failed = Brisanje nije uspjelo

community-settings-leave-failed = Napuštanje nije uspjelo

community-settings-auth-title = Ovaj relej koristi AUTH

community-settings-auth-text = AUTH releji traže da se svaka aplikacija prijavi svojim Nostr ključem. Vector se prijavljuje u tvoje ime, pa relej pri svakom povezivanju može povezati tvoj npub s ovom zajednicom. Bez AUTH-a relej ovu zajednicu vidi samo preko anonimnih ključeva protokola Concord. Za brže povezivanje i više privatnosti koristi releje bez AUTH-a.

community-settings-relays-max = Najviše releja: { $max }.

community-settings-relays-checking = Provjera novih releja

community-settings-relay-refused = Ovaj relej ne može primiti zajednicu

community-settings-relay-cant-hold = { $relay } ne može primiti ovu zajednicu.

community-settings-move-title = Prije premještanja zajednice

community-settings-move-text = { $cautions }<br><br>Svejedno premjestiti?

community-settings-move-anyway = Svejedno premjesti

community-settings-moving = Prelazak na nove releje

community-settings-moved = Svi će za zajednicom preći na nove releje

community-settings-moved-gaps = Premješteno, uz nekoliko praznina

community-settings-unban-failed = Skidanje bana nije uspjelo

community-settings-report-copied = Izvještaj o sinhronizaciji je kopiran

community-settings-report-unread = Izvještaj se ne može pročitati.

community-settings-audit-unread = Dnevnik aktivnosti se ne može pročitati.

community-settings-caution-throttled = Usporavanje pri kratkom nizu probnih događaja: { $relays }. Na releju s ograničenim brojem zahtjeva objave se u gužvi mogu izgubiti, a zajednica ispasti iz sinhronizacije.

community-settings-caution-tor = { $count ->
    [1] Relej { $relays } je dostupan samo preko Tora. Članovi koji Vector koriste preko Standardne veze ili I2P-a neće mu moći pristupiti.
    [one] Releji { $relays } su dostupni samo preko Tora. Članovi koji Vector koriste preko Standardne veze ili I2P-a neće im moći pristupiti.
    [few] Releji { $relays } su dostupni samo preko Tora. Članovi koji Vector koriste preko Standardne veze ili I2P-a neće im moći pristupiti.
   *[other] Releji { $relays } su dostupni samo preko Tora. Članovi koji Vector koriste preko Standardne veze ili I2P-a neće im moći pristupiti.
}

community-settings-caution-tor-last = { $count ->
    [1] Relej { $relays } je dostupan samo preko Tora. Članovi koji Vector koriste preko Standardne veze ili I2P-a neće mu moći pristupiti, a kako drugih releja nema, izgubili bi ovu zajednicu.
    [one] Releji { $relays } su dostupni samo preko Tora. Članovi koji Vector koriste preko Standardne veze ili I2P-a neće im moći pristupiti, a kako drugih releja nema, izgubili bi ovu zajednicu.
    [few] Releji { $relays } su dostupni samo preko Tora. Članovi koji Vector koriste preko Standardne veze ili I2P-a neće im moći pristupiti, a kako drugih releja nema, izgubili bi ovu zajednicu.
   *[other] Releji { $relays } su dostupni samo preko Tora. Članovi koji Vector koriste preko Standardne veze ili I2P-a neće im moći pristupiti, a kako drugih releja nema, izgubili bi ovu zajednicu.
}

community-settings-caution-i2p = { $count ->
    [1] Relej { $relays } je dostupan samo preko I2P-a. Članovi koji Vector koriste preko Standardne veze ili Tora neće mu moći pristupiti.
    [one] Releji { $relays } su dostupni samo preko I2P-a. Članovi koji Vector koriste preko Standardne veze ili Tora neće im moći pristupiti.
    [few] Releji { $relays } su dostupni samo preko I2P-a. Članovi koji Vector koriste preko Standardne veze ili Tora neće im moći pristupiti.
   *[other] Releji { $relays } su dostupni samo preko I2P-a. Članovi koji Vector koriste preko Standardne veze ili Tora neće im moći pristupiti.
}

community-settings-caution-i2p-last = { $count ->
    [1] Relej { $relays } je dostupan samo preko I2P-a. Članovi koji Vector koriste preko Standardne veze ili Tora neće mu moći pristupiti, a kako drugih releja nema, izgubili bi ovu zajednicu.
    [one] Releji { $relays } su dostupni samo preko I2P-a. Članovi koji Vector koriste preko Standardne veze ili Tora neće im moći pristupiti, a kako drugih releja nema, izgubili bi ovu zajednicu.
    [few] Releji { $relays } su dostupni samo preko I2P-a. Članovi koji Vector koriste preko Standardne veze ili Tora neće im moći pristupiti, a kako drugih releja nema, izgubili bi ovu zajednicu.
   *[other] Releji { $relays } su dostupni samo preko I2P-a. Članovi koji Vector koriste preko Standardne veze ili Tora neće im moći pristupiti, a kako drugih releja nema, izgubili bi ovu zajednicu.
}

community-art-upload-stopped = Otpremanje je zaustavljeno

community-art-icon-failed = Ikona nije ažurirana

community-art-pick-icon = Odaberi ikonu zajednice

community-art-pick-image = Odaberi sliku

community-art-unreadable = Ta slika se ne može pročitati
