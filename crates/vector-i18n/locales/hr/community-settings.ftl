### Postavke zajednice: njezine stranice i odjeljci.

## Stranice

community-settings-page-overview = Pregled
community-settings-page-relays = Releji
community-settings-page-roles = Uloge
community-settings-page-bans = Banovi
community-settings-page-audit = Zapisnik aktivnosti

## Odjeljci unutar stranica. .keys svakog odjeljka su riječi po kojima ga pretraga pronalazi, odvojene razmakom.

community-settings-section-identity = Ikona i naziv
    .keys = ikona avatar logo slika naziv ime naslov preimenuj
community-settings-section-banner = Banner
    .keys = banner naslovnica zaglavlje slika pozadina
community-settings-section-description = Opis
    .keys = opis o sažetak bio
community-settings-section-system-messages = Sistemske poruke
    .keys = sistemske poruke pridruživanje odlazak pridružio otišao dobrodošlica kanal
community-settings-section-landing-channel = Početni kanal
    .keys = početni kanal prvi početak novi članovi pravila dobrodošlica provjera captcha uvod
community-settings-section-relay-list = Releji koji hostaju
    .keys = releji poslužitelji hosting mreža nostr
community-settings-section-voice-relays = Glasovni releji
    .keys = glasovni releji iroh pozivi zvuk
community-settings-section-ban-list = Banovani članovi
    .keys = banovi banovani odbanuj blokirani uklonjeni
community-settings-section-audit-list = Zapisnik aktivnosti
    .keys = zapisnik aktivnosti povijest promjene radnje tko kada zapis

## Provjera adrese releja pri dodavanju

community-settings-relay-invalid = To nije adresa releja.
community-settings-relay-scheme = Koristi wss:// ili ws:// za .onion ili .i2p adresu.
community-settings-relay-listed = Taj relej je već na popisu.
community-settings-voice-relay-scheme = Glasovni relej je https:// adresa.
community-settings-voice-relays-max = { $count ->
    [one] Najviše { $count } glasovni relej.
    [few] Najviše { $count } glasovna releja.
   *[other] Najviše { $count } glasovnih releja.
}

## Pregled

community-settings-new = Novo
community-settings-add-banner = Dodaj banner
community-settings-no-banner = Nema bannera
community-settings-change-icon = Promijeni ikonu
community-settings-change-banner = Promijeni banner
community-settings-remove = Ukloni
community-settings-remove-banner = Ukloni banner
community-settings-name = Naziv zajednice
community-settings-icon-hint = Ikona se prikazuje na traci i uz svaku pozivnicu. Kvadratne slike se najbolje obrezuju.
community-settings-description-hint = O čemu je ova zajednica
community-settings-system-messages = Poruke o pridruživanju i odlasku
community-settings-system-messages-hint = U privatnom kanalu vide ih samo članovi koji ga mogu čitati.
community-settings-landing = Gdje novi članovi počinju
community-settings-landing-hint = Otvara se prvi nakon pridruživanja, dok ne odaberu drugi kanal.
community-settings-landing-first = Prvi kanal koji mogu čitati
community-settings-system-messages-off = Isključeno

## Releji

community-settings-auth-tip = Što znači AUTH
community-settings-add = Dodaj
community-settings-no-relays = Za ovu zajednicu nema zabilježenih releja.
community-settings-iroh-relays = Koriste se javni iroh releji, koje vodi n0.
community-settings-learn-more = Saznaj više
community-settings-relays-lede = Svaka poruka, kanal i popis članova u ovoj zajednici živi na ovim relejima, sveobuhvatno šifriran.
community-settings-relays-hint = Novi relej se provjerava i dobiva cijelu povijest ove zajednice prije nego što se itko prebaci na njega, a stari releji javljaju članovima kamo su svi otišli.
community-settings-relay-auth = Auth
community-settings-voice-relays-lede = Glasovni kanali spajaju se preko ovih releja, sveobuhvatno šifrirano. Svaki relej vidi odakle se pozivatelji spajaju.

## Banovi

community-settings-no-matches = Nema rezultata.
community-settings-no-bans = Nitko nije banovan iz ove zajednice.
community-settings-select-all = Odaberi sve ({ $count })
community-settings-deselect-all = Poništi odabir svih ({ $count })
community-settings-select-matches = Odaberi rezultate ({ $count })
community-settings-deselect-matches = Poništi odabir rezultata ({ $count })
community-settings-bans-lede = Banovani član je utišan svugdje u ovoj zajednici i ne može se ponovno pridružiti dok ga se ne odbanuje.
community-settings-bans-count = { $count } od { $max }
community-settings-unban-all = Odbanuj sve
community-settings-unban = Odbanuj { $count }
community-settings-unbanning = Odbanjivanje { $count }...
community-settings-selected = { $count ->
    [one] Odabran { $count } član
    [few] Odabrana { $count } člana
   *[other] Odabrano { $count } članova
}
community-settings-clear = Očisti

## Zapisnik aktivnosti

community-settings-audit-reading = Čitam povijest ove zajednice…
community-settings-audit-empty = Ovdje se još ništa nije dogodilo.
community-settings-show-more = Prikaži više
community-settings-audit-compacted = Dio povijesti od prije rotacije ključeva koju ovaj uređaj nije doživio ne može se pročitati.
community-settings-sync-report = Izvješće o sinkronizaciji
community-settings-refresh = Osvježi
community-settings-audit-lede = Svaka promjena u ovoj zajednici, potpisana od onoga tko ju je napravio.

## Traka za spremanje

community-settings-saving-progress = Spremanje { $percent }%
community-settings-saving = Spremanje...
community-settings-save-before-closing = Spremi ili poništi promjene prije zatvaranja
community-settings-unsaved = Imaš nespremljenih promjena
community-settings-reset = Poništi
community-settings-save = Spremi promjene

community-settings-unnamed = Zajednica

## Izvješće o sinkronizaciji, dijagnostika naprednog načina. Nalazi ostaju na engleskom, kao u kopiranom izvješću.

community-settings-report-reading = Čitam upravljačku ravninu…
community-settings-report-flagged = Vrijedi pogledati
community-settings-report-full = Cijelo izvješće
community-settings-report-lede = Kako ovaj uređaj čita zajednicu. Samo verzije i kratki ID-ovi, sigurno za dijeljenje.
community-settings-report-close = Zatvori
community-settings-report-copy = Kopiraj izvješće

## Napuštanje ili brisanje zajednice

community-settings-not-deleted = Nije izbrisano
community-settings-not-deleted-text = Naziv se nije podudarao, pa ništa nije promijenjeno.
community-settings-delete-failed = Brisanje nije uspjelo
community-settings-leave-failed = Napuštanje nije uspjelo

## Releji

community-settings-auth-title = Ovaj relej koristi AUTH
community-settings-auth-text = AUTH releji traže od svake aplikacije prijavu njezinim Nostr ključem. Vector se prijavljuje kao ti, pa relej može povezati tvoj npub s ovom zajednicom svaki put kad se spojiš. Bez AUTH-a relej vidi ovu zajednicu samo preko Concordovih anonimnih ključeva.

    Za brže veze i više privatnosti koristi releje bez AUTH-a.
community-settings-relays-max = Najviše { $max } releja.
community-settings-relays-checking = Provjeravam nove releje
community-settings-relay-refused = Ovaj relej ne može hostati zajednicu
community-settings-relay-cant-hold = { $relay } ne može držati ovu zajednicu.
community-settings-move-title = Prije nego se zajednica premjesti
community-settings-move-text = { $cautions }<br><br>Ipak premjestiti?
community-settings-move-anyway = Ipak premjesti
community-settings-moving = Premještanje na nove releje
community-settings-moved = Svi će slijediti zajednicu na njezine nove releje
community-settings-moved-gaps = Premješteno, uz nekoliko praznina
community-settings-unban-failed = Odbanjivanje nije uspjelo
community-settings-report-copied = Izvješće o sinkronizaciji kopirano
community-settings-report-unread = Izvješće se nije moglo pročitati.
community-settings-audit-unread = Zapisnik aktivnosti nije se mogao pročitati.

## Što može poći po zlu pri premještanju na ove releje. $relays je popis adresa releja, a
## $count koliko ih je.

community-settings-caution-throttled = { $relays } je usporio kratak naval probnih događaja. Zajednica na relej s ograničenjem brzine može gubiti objave i izgubiti sinkronizaciju kad je zauzeta.
community-settings-caution-tor = { $count ->
    [one] { $relays } je dostupan samo preko Tora. Članovi koji koriste Vector preko Standardno ili I2P neće doći do njega.
   *[other] { $relays } su dostupni samo preko Tora. Članovi koji koriste Vector preko Standardno ili I2P neće doći do njih.
}
community-settings-caution-tor-last = { $count ->
    [one] { $relays } je dostupan samo preko Tora. Članovi koji koriste Vector preko Standardno ili I2P neće doći do njega, a bez drugog releja izgubili bi ovu zajednicu.
   *[other] { $relays } su dostupni samo preko Tora. Članovi koji koriste Vector preko Standardno ili I2P neće doći do njih, a bez drugog releja izgubili bi ovu zajednicu.
}
community-settings-caution-i2p = { $count ->
    [one] { $relays } je dostupan samo preko I2P-a. Članovi koji koriste Vector preko Standardno ili Tor neće doći do njega.
   *[other] { $relays } su dostupni samo preko I2P-a. Članovi koji koriste Vector preko Standardno ili Tor neće doći do njih.
}
community-settings-caution-i2p-last = { $count ->
    [one] { $relays } je dostupan samo preko I2P-a. Članovi koji koriste Vector preko Standardno ili Tor neće doći do njega, a bez drugog releja izgubili bi ovu zajednicu.
   *[other] { $relays } su dostupni samo preko I2P-a. Članovi koji koriste Vector preko Standardno ili Tor neće doći do njih, a bez drugog releja izgubili bi ovu zajednicu.
}

## Promjena ikone ili bannera zajednice

community-art-upload-stopped = Prijenos je zaustavljen
community-art-icon-failed = Ikona se nije mogla ažurirati
community-art-pick-icon = Odaberi ikonu zajednice
community-art-pick-image = Odaberi sliku
community-art-unreadable = Ta slika se nije mogla pročitati
