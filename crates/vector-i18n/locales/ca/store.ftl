### L’App Store: navegar, la pàgina d’una aplicació i els seus permisos.

store-title = App Store

## El que cal per jugar una aplicació, dins de «Fet per a …» i «Per a …»

store-needs-keys = un teclat
store-needs-pad = un comandament
store-needs-touch = una pantalla tàctil
store-needs-keys-pad = un teclat o un comandament
store-needs-keys-touch = un teclat o una pantalla tàctil
store-needs-pad-touch = un comandament o una pantalla tàctil
store-needs-all = un teclat, un comandament o una pantalla tàctil
store-needs-none = un teclat i un ratolí
store-for = Per a { $needs }
store-made-for = Fet per a { $needs }, que aquest dispositiu sembla no tenir

## Controls

store-control-touch = Tàctil
store-control-keys = Teclat i ratolí
store-control-pad = Comandament

## Accions

store-play = Juga
store-open = Obre
store-launching = Iniciant...
store-opening = Obrint...
store-update = Actualitza
store-install = Instal·la
store-update-ready = Actualització a punt
store-see-all = Mostra-ho tot
store-play-with-friends = Juga amb amics
store-details = Detalls
store-edit-listing = Edita la fitxa
store-copy-link = Copia l’enllaç
store-refresh = Actualitza
store-try-again = Torna-ho a provar
store-uninstall = Desinstal·la { $name }

## Quan es va jugar una aplicació per última vegada

store-played-now = ara mateix
store-played-minutes = fa { $count } min
store-played-hours = fa { $count } h
store-played-days = fa { $count } d
store-played = Jugat { $when }
store-not-played = Encara no s’hi ha jugat

## La barra lateral i els xips del telèfon

store-discover = Descobreix
store-library = Biblioteca
store-updates = Actualitzacions
store-all-apps = Totes les aplicacions
store-all = Totes
store-categories = Categories
store-apps-tools = Aplicacions i eines
store-fewer = Menys
store-more = { $count } més
store-this-device = Aquest dispositiu
store-no-controls = No s’ha trobat cap control
store-add-controller = Prem un botó d’un comandament per afegir-lo
store-fit-only = Només les compatibles
store-fits = Compatible amb aquest dispositiu
store-search = Cerca
store-results = Resultats
store-app-count = { $count ->
    [one] { $count } aplicació
   *[other] { $count } aplicacions
}

## Descobreix

store-spotlight-together = Jugueu junts
store-spotlight-new = Novetats a l’App Store
store-shelf-controller = Agafa el comandament
store-shelf-touch = Juga allà on vulguis
store-shelf-keys = Fet per a teclat i ratolí
store-shelf-recent = Continua jugant
store-shelf-together = Jugueu junts
store-new-arrivals = Novetats
store-browse = Explora per categoria

## Llistes

store-updates-ready = { $count ->
    [one] { $count } actualització a punt
   *[other] { $count } actualitzacions a punt
}
store-updating = Actualitzant
store-update-all = Actualitza-ho tot
store-no-results = Cap resultat per a «{ $query }»
store-no-results-hint = Prova amb un nom, un creador o un tipus de joc
store-library-empty = Encara no hi ha res instal·lat
store-library-empty-hint = Les aplicacions que instal·lis des de l’App Store són aquí
store-discover-apps = Descobreix aplicacions
store-up-to-date = Estàs al dia
store-up-to-date-hint = Totes les aplicacions que tens són a la versió més nova
store-nothing-fits = Res d’això és compatible amb aquest dispositiu
store-nothing-fits-hint = Estan fetes per a altres controls
store-unfit = { $count ->
    [one] { $count } més està feta per a altres controls
   *[other] { $count } més estan fetes per a altres controls
}
store-showing-unfit = També es mostra el que potser no és compatible
store-show = Mostra
store-hide = Amaga
store-loading = Obrint l’App Store
store-failed = L’App Store no s’ha carregat

## La pàgina d’una aplicació

store-unknown-maker = Creador desconegut
store-version = Versió
store-you-have = Tens { $version }
store-size = Mida
store-released = Publicada
store-players = Jugadors
store-kind = Tipus
store-multiplayer = Multijugador
store-solo = Individual
store-app = Aplicació
store-game = Joc
store-plays-with = Es juga amb
store-about = Quant a
store-whats-new = Novetats
store-version-number = Versió { $version }
store-publisher = Editor
store-developer = Desenvolupador
store-category = Categoria
store-installed = Instal·lada
store-source = Codi font
store-app-id = ID de l’aplicació
store-information = Informació

## Permisos

store-permissions = Permisos
store-permissions-loading = Carregant els permisos…
store-permissions-hint = El que { $name } pot usar. Desactiva’n qualsevol en qualsevol moment.
store-permissions-reset = Restableix els permisos

## Al voltant de la botiga

store-search-placeholder = Cerca a l’App Store
store-refresh-failed = No s’ha pogut actualitzar l’App Store
store-link-copied = Enllaç de l’aplicació copiat
store-installing = Instal·lant
store-uninstalling = Desinstal·lant...
store-failed-action = Ha fallat
store-uninstall-title = Desinstal·lar { $name }?
store-uninstall-text = Això traurà l’aplicació del teu dispositiu. Pots tornar-la a instal·lar quan vulguis.
store-uninstall-confirm = Desinstal·la
store-uninstalled = Aplicació desinstal·lada
store-install-first = Instal·la-la primer

## Jugar amb amics: triar un xat al qual enviar l’aplicació

store-friends-search = Cerca xats
store-friends-community = Comunitat
store-friends-dm = Missatge directe
store-friends-hint = Envia { $name } a un xat i t’obrirà
store-friends-no-chats = Encara no hi ha xats: inicia’n un per jugar junts
store-friends-no-match = Cap xat coincideix
store-friends-send = Envia

## Demanar permisos abans que s’obri una aplicació

store-permissions-none = No hi ha permisos disponibles
store-permissions-failed = No s’han pogut carregar els permisos
store-permissions-ask = { $name } demana accés
store-permissions-ask-text = Activa el que no tinguis problema a compartir. Potser funciona amb menys, i ho pots canviar més endavant a la seva pàgina de l’App Store.
store-permissions-continue = Continua
store-filter-all = Tots
store-filter-vector = Vector
store-filter-steam = Steam
store-steam-activity-shown = Es mostra que hi jugues. Fes clic per mantenir aquest joc en privat
store-steam-activity-hidden = En privat. Fes clic per mostrar que hi jugues
store-steam-playing = Jugant
store-filter-programs = Programes
store-add-program = Afegeix un programa
store-programs-empty = Encara no hi ha programes
store-add-program-hint = Tria l’.exe d’un joc per usar-hi la superposició
store-add-program-hint-mac = Tria l’aplicació d’un joc per usar-hi la superposició
store-add-program-hint-linux = Tria el programa, l’AppImage o l’.exe d’un joc per usar-hi la superposició
store-program-remove = Treu de la Biblioteca
store-program-not-exe = Vector no es pot posar damunt d’aquest programa
store-program-failed = No s’ha pogut iniciar aquest programa
store-program-missing = { $name } ja no hi és. Treu-lo de la Biblioteca i torna’l a afegir
store-program-not-executable = { $name } no té permís d’execució. Fes-lo executable a les propietats del fitxer, o amb chmod +x, i torna-ho a provar
store-program-needs-wine = Instal·la Wine per obrir programes de Windows aquí
store-program-closed = { $name } s’ha tancat tan bon punt s’ha obert
store-program-closed-appimage = { $name } s’ha tancat tan bon punt s’ha obert. Algunes AppImage necessiten tenir FUSE (libfuse2) instal·lat
store-overlay-shown = Té la superposició. Fes clic per desactivar-la en aquest joc
store-overlay-hidden = Sense superposició en aquest joc. Fes clic per activar-la
