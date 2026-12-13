### App Store: pregledavanje, stranica aplikacije i njezina dopuštenja.

store-title = App Store

## Što je potrebno za igranje aplikacije, unutar „Napravljeno za …” i „Za …”

store-needs-keys = tipkovnicu
store-needs-pad = kontroler
store-needs-touch = zaslon osjetljiv na dodir
store-needs-keys-pad = tipkovnicu ili kontroler
store-needs-keys-touch = tipkovnicu ili zaslon osjetljiv na dodir
store-needs-pad-touch = kontroler ili zaslon osjetljiv na dodir
store-needs-all = tipkovnicu, kontroler ili zaslon osjetljiv na dodir
store-needs-none = tipkovnicu i miš
store-for = Za { $needs }
store-made-for = Napravljeno za { $needs }, a čini se da ovaj uređaj to nema

## Kontrole

store-control-touch = Dodir
store-control-keys = Tipkovnica i miš
store-control-pad = Kontroler

## Radnje

store-play = Igraj
store-open = Otvori
store-launching = Pokretanje...
store-opening = Otvaranje...
store-update = Ažuriraj
store-install = Instaliraj
store-update-ready = Ažuriranje spremno
store-see-all = Prikaži sve
store-play-with-friends = Igraj s prijateljima
store-details = Pojedinosti
store-edit-listing = Uredi unos
store-copy-link = Kopiraj poveznicu
store-refresh = Osvježi
store-try-again = Pokušaj ponovno
store-uninstall = Deinstaliraj { $name }

## Kad je aplikacija zadnji put igrana

store-played-now = upravo sada
store-played-minutes = prije { $count } min
store-played-hours = prije { $count } h
store-played-days = prije { $count } d
store-played = Igrano { $when }
store-not-played = Još nije igrano

## Bočna traka i čipovi na telefonu

store-discover = Otkrij
store-library = Biblioteka
store-updates = Ažuriranja
store-all-apps = Sve aplikacije
store-all = Sve
store-categories = Kategorije
store-apps-tools = Aplikacije i alati
store-fewer = Manje
store-more = Još { $count }
store-this-device = Ovaj uređaj
store-no-controls = Nema pronađenih kontrola
store-add-controller = Pritisni gumb na kontroleru da ga dodaš
store-fit-only = Samo što odgovara
store-fits = Odgovara ovom uređaju
store-search = Traži
store-results = Rezultati
store-app-count = { $count ->
    [one] { $count } aplikacija
    [few] { $count } aplikacije
   *[other] { $count } aplikacija
}

## Otkrij

store-spotlight-together = Igrajte zajedno
store-spotlight-new = Novo u App Storeu
store-shelf-controller = Uzmi svoj kontroler
store-shelf-touch = Igraj u pokretu
store-shelf-keys = Napravljeno za tipkovnicu i miš
store-shelf-recent = Vrati se u igru
store-shelf-together = Igrajte zajedno
store-new-arrivals = Nove aplikacije
store-browse = Pregledaj po kategoriji

## Popisi

store-updates-ready = { $count ->
    [one] { $count } ažuriranje spremno
    [few] { $count } ažuriranja spremna
   *[other] { $count } ažuriranja spremno
}
store-updating = Ažuriranje
store-update-all = Ažuriraj sve
store-no-results = Nema rezultata za „{ $query }”
store-no-results-hint = Pokušaj s imenom, autorom ili vrstom igre
store-library-empty = Još ništa nije instalirano
store-library-empty-hint = Aplikacije koje instaliraš iz App Storea pojavit će se ovdje
store-discover-apps = Otkrij aplikacije
store-up-to-date = Sve je ažurno
store-up-to-date-hint = Sve tvoje aplikacije imaju najnoviju verziju
store-nothing-fits = Ništa ovdje ne odgovara ovom uređaju
store-nothing-fits-hint = Ovo je napravljeno za druge kontrole
store-unfit = { $count ->
    [one] Još { $count } aplikacija napravljena je za druge kontrole
    [few] Još { $count } aplikacije napravljene su za druge kontrole
   *[other] Još { $count } aplikacija napravljeno je za druge kontrole
}
store-showing-unfit = Prikazuje se i ono što možda ne odgovara ovom uređaju
store-show = Prikaži
store-hide = Sakrij
store-loading = Otvaranje App Storea
store-failed = App Store se nije učitao

## Stranica aplikacije

store-unknown-maker = Nepoznati autor
store-version = Verzija
store-you-have = Imaš { $version }
store-size = Veličina
store-released = Objavljeno
store-players = Igrači
store-kind = Vrsta
store-multiplayer = Za više igrača
store-solo = Za jednog igrača
store-app = Aplikacija
store-game = Igra
store-plays-with = Igra se s
store-about = O aplikaciji
store-whats-new = Što je novo
store-version-number = Verzija { $version }
store-publisher = Izdavač
store-developer = Programer
store-category = Kategorija
store-installed = Instalirano
store-source = Izvor
store-app-id = ID aplikacije
store-information = Informacije

## Dopuštenja

store-permissions = Dopuštenja
store-permissions-loading = Učitavanje dopuštenja…
store-permissions-hint = Što { $name } smije koristiti. Bilo što možeš isključiti u svakom trenutku.
store-permissions-reset = Poništi dopuštenja

## Oko trgovine

store-search-placeholder = Pretraži App Store
store-refresh-failed = Osvježavanje App Storea nije uspjelo
store-link-copied = Poveznica aplikacije kopirana
store-installing = Instaliranje
store-uninstalling = Deinstaliranje...
store-failed-action = Nije uspjelo
store-uninstall-title = Deinstalirati { $name }?
store-uninstall-text = Ovo će ukloniti aplikaciju s tvog uređaja. Možeš je ponovno instalirati bilo kada.
store-uninstall-confirm = Deinstaliraj
store-uninstalled = Aplikacija deinstalirana
store-install-first = Prvo je instaliraj

## Igranje s prijateljima: odabir chata kojem se šalje aplikacija

store-friends-search = Pretraži chatove
store-friends-community = Zajednica
store-friends-dm = Izravna poruka
store-friends-hint = Pošalji { $name } u chat i otvorit će se i tebi
store-friends-no-chats = Još nema chatova: pokreni jedan da zaigrate zajedno
store-friends-no-match = Nijedan chat ne odgovara
store-friends-send = Pošalji

## Traženje dopuštenja prije otvaranja aplikacije

store-permissions-none = Nema dostupnih dopuštenja
store-permissions-failed = Učitavanje dopuštenja nije uspjelo
store-permissions-ask = { $name } traži pristup
store-permissions-ask-text = Uključi ono što si spreman podijeliti. Možda će raditi i s manje, a to možeš promijeniti kasnije na njezinoj stranici u App Storeu.
store-permissions-continue = Nastavi
