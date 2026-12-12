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
store-made-for = Gemaakt voor { $needs }, wat dit apparaat niet lijkt te hebben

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
store-more = { $count } meer
store-this-device = Dit apparaat
store-no-controls = Geen besturing gevonden
store-add-controller = Druk op een knop van een controller om hem toe te voegen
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
store-shelf-touch = Speel onderweg
store-shelf-keys = Gemaakt voor toetsenbord en muis
store-shelf-recent = Ga weer verder
store-shelf-together = Samen spelen
store-new-arrivals = Nieuw binnen
store-browse = Bladeren per categorie

## Lists

store-updates-ready = { $count ->
    [one] { $count } update beschikbaar
   *[other] { $count } updates beschikbaar
}
store-updating = Bijwerken
store-update-all = Alles bijwerken
store-no-results = Geen resultaten voor “{ $query }”
store-no-results-hint = Probeer een naam, een maker of een soort spel
store-library-empty = Nog niets geïnstalleerd
store-library-empty-hint = Apps die je uit de App Store installeert, staan hier
store-discover-apps = Apps ontdekken
store-up-to-date = Alles is bijgewerkt
store-up-to-date-hint = Elke app die je hebt, heeft de nieuwste versie
store-nothing-fits = Hier past niets bij dit apparaat
store-nothing-fits-hint = Deze zijn gemaakt voor andere besturing
store-unfit = { $count ->
    [one] { $count } andere is gemaakt voor andere besturing
   *[other] { $count } andere zijn gemaakt voor andere besturing
}
store-showing-unfit = Toont wat mogelijk niet bij dit apparaat past
store-show = Tonen
store-hide = Verbergen
store-loading = De App Store openen
store-failed = De App Store is niet geladen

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
store-game = Spel
store-plays-with = Te bedienen met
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
store-permissions-hint = Wat { $name } mag gebruiken. Zet ze op elk moment uit.
store-permissions-reset = Machtigingen herstellen

## Around the store

store-search-placeholder = De App Store doorzoeken
store-refresh-failed = Kon de App Store niet vernieuwen
store-link-copied = App-link gekopieerd
store-installing = Installeren
store-uninstalling = Verwijderen...
store-failed-action = Mislukt
store-uninstall-title = { $name } verwijderen?
store-uninstall-text = Hiermee wordt de app van je apparaat verwijderd. Je kunt hem altijd opnieuw installeren.
store-uninstall-confirm = Verwijderen
store-uninstalled = App verwijderd
store-install-first = Installeer hem eerst

## Playing with friends: picking a chat to send the app to

store-friends-search = Chats zoeken
store-friends-community = Community
store-friends-dm = Privébericht
store-friends-hint = Stuur { $name } naar een chat, en hij opent voor jou
store-friends-no-chats = Nog geen chats: begin er een om samen te spelen
store-friends-no-match = Geen chats gevonden
store-friends-send = Verzenden

## Asking for permissions before an app opens

store-permissions-none = Geen machtigingen beschikbaar
store-permissions-failed = Kon machtigingen niet laden
store-permissions-ask = { $name } vraagt om toegang
store-permissions-ask-text = Zet aan wat je wilt delen. Het werkt misschien ook met minder, en je kunt dit later wijzigen op de App Store-pagina.
store-permissions-continue = Doorgaan
