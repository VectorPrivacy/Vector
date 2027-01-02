### da: machine-drafted, awaiting review by native speakers.
store-title = App Store

store-needs-keys = et tastatur
store-needs-pad = en controller
store-needs-touch = en touchskærm
store-needs-keys-pad = et tastatur eller en controller
store-needs-keys-touch = et tastatur eller en touchskærm
store-needs-pad-touch = en controller eller en touchskærm
store-needs-all = et tastatur, en controller eller en touchskærm
store-needs-none = et tastatur og en mus
store-for = Til { $needs }
store-made-for = Lavet til { $needs }, som denne enhed ikke ser ud til at have

store-control-touch = Touch
store-control-keys = Tastatur og mus
store-control-pad = Controller

store-play = Spil
store-open = Åbn
store-launching = Starter...
store-opening = Åbner...
store-update = Opdatér
store-install = Installér
store-update-ready = Opdatering klar
store-see-all = Se alle
store-play-with-friends = Spil med venner
store-details = Detaljer
store-edit-listing = Redigér appside
store-copy-link = Kopiér link
store-refresh = Opdatér
store-try-again = Prøv igen
store-uninstall = Afinstallér { $name }

store-played-now = lige nu
store-played-minutes = for { $count } min. siden
store-played-hours = for { $count } t siden
store-played-days = for { $count } d siden
store-played = Spillet { $when }
store-not-played = Ikke spillet endnu

store-discover = Opdag
store-library = Bibliotek
store-updates = Opdateringer
store-all-apps = Alle apps
store-all = Alle
store-categories = Kategorier
store-apps-tools = Apps og værktøjer
store-fewer = Færre
store-more = { $count } flere
store-this-device = Denne enhed
store-no-controls = Ingen styring fundet
store-add-controller = Tryk på en knap på en controller for at tilføje den
store-fit-only = Kun det, der passer
store-fits = Passer til denne enhed
store-search = Søg
store-results = Resultater
store-app-count = { $count ->
    [one] { $count } app
   *[other] { $count } apps
}

store-spotlight-together = Spil sammen
store-spotlight-new = Nyt i App Store
store-shelf-controller = Find controlleren frem
store-shelf-touch = Spil på farten
store-shelf-keys = Lavet til tastatur og mus
store-shelf-recent = Spil videre
store-shelf-together = Spil sammen
store-new-arrivals = Nyheder
store-browse = Se efter kategori

store-updates-ready = { $count ->
    [one] { $count } opdatering klar
   *[other] { $count } opdateringer klar
}
store-updating = Opdaterer
store-update-all = Opdatér alle
store-no-results = Ingen resultater for ”{ $query }”
store-no-results-hint = Prøv et navn, en udvikler eller en type spil
store-library-empty = Intet installeret endnu
store-library-empty-hint = Apps, du installerer fra App Store, vises her
store-discover-apps = Opdag apps
store-up-to-date = Alt er opdateret
store-up-to-date-hint = Alle dine apps er i den nyeste version
store-nothing-fits = Intet her passer til denne enhed
store-nothing-fits-hint = Disse er lavet til anden styring
store-unfit = { $count ->
    [one] { $count } mere er lavet til anden styring
   *[other] { $count } mere er lavet til anden styring
}
store-showing-unfit = Viser også det, der måske ikke passer til denne enhed
store-show = Vis
store-hide = Skjul
store-loading = Åbner App Store
store-failed = App Store kunne ikke indlæses

store-unknown-maker = Ukendt udvikler
store-version = Version
store-you-have = Du har { $version }
store-size = Størrelse
store-released = Udgivet
store-players = Spillere
store-kind = Type
store-multiplayer = Multiplayer
store-solo = Solo
store-app = App
store-game = Spil
store-plays-with = Spilles med
store-about = Om
store-whats-new = Nyheder
store-version-number = Version { $version }
store-publisher = Udgiver
store-developer = Udvikler
store-category = Kategori
store-installed = Installeret
store-source = Kilde
store-app-id = App-ID
store-information = Information

store-permissions = Tilladelser
store-permissions-loading = Indlæser tilladelser…
store-permissions-hint = Det må { $name } bruge. Du kan altid slå noget fra.
store-permissions-reset = Nulstil tilladelser

store-search-placeholder = Søg i App Store
store-refresh-failed = Kunne ikke opdatere App Store
store-link-copied = Link til app kopieret
store-installing = Installerer
store-uninstalling = Afinstallerer...
store-failed-action = Fejl
store-uninstall-title = Vil du afinstallere { $name }?
store-uninstall-text = Appen fjernes fra din enhed. Du kan altid installere den igen.
store-uninstall-confirm = Afinstallér
store-uninstalled = App afinstalleret
store-install-first = Installér den først

store-friends-search = Søg i chats
store-friends-community = Fællesskab
store-friends-dm = Direkte besked
store-friends-hint = Send { $name } til en chat, så åbner den for dig
store-friends-no-chats = Ingen chats endnu: start en for at spille sammen
store-friends-no-match = Ingen chats fundet
store-friends-send = Send

store-permissions-none = Ingen tilladelser tilgængelige
store-permissions-failed = Kunne ikke indlæse tilladelser
store-permissions-ask = { $name } beder om adgang
store-permissions-ask-text = Slå det til, du er tryg ved at dele. Appen virker måske med mindre, og du kan altid ændre det på dens side i App Store.
store-permissions-continue = Fortsæt
store-filter-all = Alle
store-filter-vector = Vector
store-filter-steam = Steam
store-steam-activity-shown = Vises som Spiller. Klik for at holde dette spil privat
store-steam-activity-hidden = Holdes privat. Klik for at vise det som Spiller
store-steam-playing = Spiller
store-filter-programs = Programmer
store-add-program = Tilføj program
store-programs-empty = Ingen programmer endnu
store-add-program-hint = Vælg et spils .exe-fil for at bruge overlayet oven på det
store-add-program-hint-mac = Vælg et spils app for at bruge overlayet oven på det
store-add-program-hint-linux = Vælg et spils program, AppImage eller .exe for at bruge overlayet oven på det
store-program-remove = Fjern fra biblioteket
store-program-not-exe = Vector kan ikke ligge oven på det program
store-program-failed = Kunne ikke starte programmet
store-program-missing = { $name } findes ikke længere. Fjern det fra biblioteket, og tilføj det igen
store-program-not-executable = { $name } må ikke køres. Gør filen eksekverbar i filens egenskaber eller med chmod +x, og prøv igen
store-program-needs-wine = Installér Wine for at starte Windows-programmer her
store-program-closed = { $name } lukkede, så snart det startede
store-program-closed-appimage = { $name } lukkede, så snart det startede. Nogle AppImages kræver, at FUSE (libfuse2) er installeret
store-overlay-shown = Overlayet er slået til i dette spil. Klik for at slå det fra
store-overlay-hidden = Overlayet er slået fra i dette spil. Klik for at slå det til
