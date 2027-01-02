### nl: machine-drafted, awaiting review by native speakers.

store-title = App Store

## What an app needs to be played, inside "Made for …" and "For …"

store-needs-keys = een toetsenbord
store-needs-pad = een controller
store-needs-touch = een touchscreen
store-needs-keys-pad = een toetsenbord of een controller
store-needs-keys-touch = een toetsenbord of een touchscreen
store-needs-pad-touch = een controller of een touchscreen
store-needs-all = een toetsenbord, een controller of een touchscreen
store-needs-none = een toetsenbord en muis
store-for = Voor { $needs }
store-made-for = Gemaakt voor { $needs }, en dat lijkt dit apparaat niet te hebben

## Controls

store-control-touch = Aanraking
store-control-keys = Toetsenbord en muis
store-control-pad = Controller

## Actions

store-play = Spelen
store-open = Openen
store-launching = Starten...
store-opening = Openen...
store-update = Bijwerken
store-install = Installeren
store-update-ready = Update beschikbaar
store-see-all = Alles bekijken
store-play-with-friends = Spelen met vrienden
store-details = Details
store-edit-listing = Vermelding bewerken
store-copy-link = Link kopiëren
store-refresh = Vernieuwen
store-try-again = Opnieuw proberen
store-uninstall = { $name } verwijderen

## When an app was last played

store-played-now = zojuist
store-played-minutes = { $count } min geleden
store-played-hours = { $count } u geleden
store-played-days = { $count } d geleden
store-played = Gespeeld: { $when }
store-not-played = Nog niet gespeeld

## The sidebar and the phone's chips

store-discover = Ontdekken
store-library = Bibliotheek
store-updates = Updates
store-all-apps = Alle apps
store-all = Alles
store-categories = Categorieën
store-apps-tools = Apps en tools
store-fewer = Minder
store-more = Nog { $count }
store-this-device = Dit apparaat
store-no-controls = Geen besturing gevonden
store-add-controller = Druk op een knop van je controller om die toe te voegen
store-fit-only = Alleen wat past
store-fits = Past bij dit apparaat
store-search = Zoeken
store-results = Resultaten
store-app-count = { $count ->
    [one] { $count } app
   *[other] { $count } apps
}

## Discover

store-spotlight-together = Samen spelen
store-spotlight-new = Nieuw in de App Store
store-shelf-controller = Pak je controller
store-shelf-touch = Voor onderweg
store-shelf-keys = Gemaakt voor toetsenbord en muis
store-shelf-recent = Ga verder
store-shelf-together = Samen spelen
store-new-arrivals = Nieuw binnen
store-browse = Per categorie bekijken

## Lists

store-updates-ready = { $count ->
    [one] { $count } update beschikbaar
   *[other] { $count } updates beschikbaar
}
store-updating = Bijwerken
store-update-all = Alles bijwerken
store-no-results = Geen resultaten voor ‘{ $query }’
store-no-results-hint = Probeer een naam, een maker of een soort game
store-library-empty = Nog niets geïnstalleerd
store-library-empty-hint = Apps die je uit de App Store installeert, staan hier
store-discover-apps = Apps ontdekken
store-up-to-date = Alles is bijgewerkt
store-up-to-date-hint = Al je apps hebben de nieuwste versie
store-nothing-fits = Hier past niets bij dit apparaat
store-nothing-fits-hint = Deze zijn gemaakt voor andere besturing
store-unfit = { $count ->
    [one] Nog { $count } app is gemaakt voor andere besturing
   *[other] Nog { $count } apps zijn gemaakt voor andere besturing
}
store-showing-unfit = Je ziet ook apps die misschien niet bij dit apparaat passen
store-show = Tonen
store-hide = Verbergen
store-loading = De App Store openen
store-failed = De App Store kan niet laden

## An app's page

store-unknown-maker = Onbekende maker
store-version = Versie
store-you-have = Je hebt { $version }
store-size = Grootte
store-released = Verschenen
store-players = Spelers
store-kind = Soort
store-multiplayer = Multiplayer
store-solo = Solo
store-app = App
store-game = Game
store-plays-with = Besturing
store-about = Over
store-whats-new = Wat is er nieuw
store-version-number = Versie { $version }
store-publisher = Uitgever
store-developer = Ontwikkelaar
store-category = Categorie
store-installed = Geïnstalleerd
store-source = Bron
store-app-id = App-ID
store-information = Informatie

## Permissions

store-permissions = Machtigingen
store-permissions-loading = Machtigingen laden…
store-permissions-hint = Wat { $name } mag gebruiken. Je kunt alles op elk moment uitzetten.
store-permissions-reset = Machtigingen herstellen

## Around the store

store-search-placeholder = De App Store doorzoeken
store-refresh-failed = App Store vernieuwen mislukt
store-link-copied = Applink gekopieerd
store-installing = Installeren
store-uninstalling = Verwijderen...
store-failed-action = Mislukt
store-uninstall-title = { $name } verwijderen?
store-uninstall-text = De app wordt van je apparaat verwijderd. Je kunt hem altijd opnieuw installeren.
store-uninstall-confirm = Verwijderen
store-uninstalled = App verwijderd
store-install-first = Installeer de app eerst

## Playing with friends: picking a chat to send the app to

store-friends-search = Chats zoeken
store-friends-community = Community
store-friends-dm = Privébericht
store-friends-hint = Stuur { $name } naar een chat, dan gaat de app ook bij jou open
store-friends-no-chats = Nog geen chats: begin er een om samen te spelen
store-friends-no-match = Geen chats gevonden
store-friends-send = Versturen

## Asking for permissions before an app opens

store-permissions-none = Geen machtigingen beschikbaar
store-permissions-failed = Machtigingen laden mislukt
store-permissions-ask = { $name } vraagt om toegang
store-permissions-ask-text = Zet aan wat je wilt toestaan. Misschien werkt de app ook met minder. Je kunt dit later wijzigen op de pagina van de app in de App Store.
store-permissions-continue = Doorgaan
store-filter-all = Alles
store-filter-vector = Vector
store-filter-steam = Steam
store-steam-activity-shown = Anderen zien dat je dit speelt. Klik om deze game privé te houden
store-steam-activity-hidden = Niemand ziet dat je dit speelt. Klik om dat wel te tonen
store-steam-playing = Bezig
store-filter-programs = Programma's
store-add-program = Programma toevoegen
store-programs-empty = Nog geen programma's
store-add-program-hint = Kies het .exe-bestand van een game om de overlay erboven te gebruiken
store-add-program-hint-mac = Kies de app van een game om de overlay erboven te gebruiken
store-add-program-hint-linux = Kies het programma, de AppImage of het .exe-bestand van een game om de overlay erboven te gebruiken
store-program-remove = Uit bibliotheek verwijderen
store-program-not-exe = Boven dat programma kan Vector niet werken
store-program-failed = Programma starten mislukt
store-program-missing = { $name } is er niet meer. Verwijder het uit de bibliotheek en voeg het opnieuw toe
store-program-not-executable = { $name } mag niet worden uitgevoerd. Maak het uitvoerbaar bij de bestandseigenschappen of met chmod +x en probeer het opnieuw
store-program-needs-wine = Installeer Wine om hier Windows-programma's te starten
store-program-closed = { $name } sloot meteen na het starten
store-program-closed-appimage = { $name } sloot meteen na het starten. Sommige AppImages hebben FUSE (libfuse2) nodig
store-overlay-shown = De overlay staat aan. Klik om die voor deze game uit te zetten
store-overlay-hidden = De overlay staat uit. Klik om die voor deze game aan te zetten
