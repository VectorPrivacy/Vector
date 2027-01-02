### nl: machine-drafted, awaiting review by native speakers.

## Pages

channel-editor-page-overview = Overzicht
channel-editor-page-permissions = Machtigingen

## Sections inside the pages.

channel-editor-section-name = Naam
    .keys = naam hernoemen titel name rename title
channel-editor-section-topic = Onderwerp
    .keys = onderwerp beschrijving over topic description about
channel-editor-section-view = Openen als
    .keys = weergave tekst spraak opent view text voice opens
channel-editor-section-private = Privacy
    .keys = privé privacy openbaar verborgen sleutel private public hidden key
channel-editor-section-timer = Zelfvernietigingstimer
    .keys = zelfvernietiging timer verdwijnen verlopen vervallen tijdelijk verwijderen self destruct disappearing expire expiry ephemeral delete
channel-editor-section-forum = Forum
    .keys = forum tags posts sorteren volgorde slot vergrendelen inactiviteit threads forum tags sort order lock inactivity
channel-editor-section-sync = Synchronisatie met categorie
    .keys = synchroniseren categorie overnemen sync category inherit
channel-editor-section-lock = Vergrendeling
    .keys = vergrendelen slot spam alleen lezen mededelingen lock lockdown locked read only announcements
channel-editor-section-targets = Rollen en leden
    .keys = rollen leden iedereen overschrijven wie roles members everyone overwrite who
channel-editor-section-perm-channel = Kanaal
    .keys = bekijken verzenden threads draden bestanden bijvoegen reacties geschiedenis berichten beheren verbergen view send threads attach files reactions history manage messages hide
channel-editor-section-perm-voice = Spraak
    .keys = verbinden spreken video prioriteit dempen geluid uitschakelen verplaatsen time-out connect speak priority mute deafen move timeout

## Permissions. Each has a name and, in .desc, what it allows.

channel-editor-perm-view = Kanaal bekijken
    .desc = Het kanaal zien en lezen. Bij een privékanaal geeft dit ook toegang tot de sleutel.
channel-editor-perm-send = Berichten versturen
    .desc = Hier berichten plaatsen. Zet je dit uit voor @everyone, dan kan alleen wie jij toestaat hier iets plaatsen.
channel-editor-perm-threads = Versturen in threads
    .desc = Antwoorden in een thread.
channel-editor-perm-attach = Bestanden bijvoegen
    .desc = Afbeeldingen, video's en bestanden delen.
channel-editor-perm-react = Reacties toevoegen
    .desc = Reageren op berichten.
channel-editor-perm-history = Berichtgeschiedenis lezen
    .desc = Lezen wat er is gezegd voordat iemand toegang tot het kanaal kreeg.
channel-editor-perm-manage = Berichten beheren
    .desc = Hier berichten verbergen van leden met een lagere rol.
channel-editor-perm-manage-threads = Threads beheren
    .desc = Posts op slot zetten en van elke post de titel en tags bewerken.
channel-editor-perm-connect = Verbinden
    .desc = Meedoen aan het gesprek van het kanaal.
channel-editor-perm-speak = Spreken
    .desc = Te horen zijn in het gesprek.
channel-editor-perm-video = Video
    .desc = Een camera of een scherm delen.
channel-editor-perm-priority = Voorrang bij spreken
    .desc = Anderen klinken zachter terwijl je spreekt.
channel-editor-perm-mute = Leden dempen
    .desc = Anderen in het gesprek dempen.
channel-editor-perm-deafen = Geluid van leden uitschakelen
    .desc = Zorgen dat anderen het gesprek niet horen.
channel-editor-perm-move = Leden verplaatsen
    .desc = Anderen tussen gesprekken verplaatsen.
channel-editor-perm-timeout = Leden een time-out geven
    .desc = Hier leden met een lagere rol een time-out geven.
channel-editor-perm-closed = Een privékanaal is alleen toegankelijk voor de rollen en leden die je toestaat.
channel-editor-perm-hides-only = Dit verbergt het kanaal alleen. Leden kunnen een openbaar kanaal nog steeds lezen: maak het privé om ze buiten te sluiten.
channel-editor-perm-locks = Het kanaal wordt privé: alleen de rollen en leden die je toestaat, kunnen lezen wat er vanaf nu wordt gezegd.

## Overview

channel-editor-view-chat = Tekst
    .desc = Berichten staan voorop.
channel-editor-view-voice = Spraak
    .desc = Opent het gesprek, met de chat ernaast.
channel-editor-view-forum = Forum
    .desc = Posts met een titel, elk met eigen reacties.
channel-editor-category-name = Categorienaam
channel-editor-channel-name = Kanaalnaam
channel-editor-topic-hint = Waar dit kanaal voor is
channel-editor-timer-lede = Nieuwe berichten hier worden na deze tijd voor iedereen verwijderd, op elk apparaat en op relays. Leden kunnen voor hun eigen berichten een kortere timer kiezen. Wijzigingen gelden alleen voor nieuwe berichten.
channel-editor-timer-lede-category = Nieuwe berichten in de kanalen van deze categorie worden na deze tijd voor iedereen verwijderd, tenzij een kanaal een eigen timer instelt.
channel-editor-timer-inherit = Categorie ({ $duration })
channel-editor-timer-inherit-off = Categorie (uit)
channel-editor-timer-off = Uit
channel-editor-opens-as-lede = Hoe het kanaal opent in de app van een lid. Dit verandert niets aan wie wat mag.
channel-editor-private = Privékanaal
channel-editor-private-voice = Alleen leden en rollen die je toelaat, kunnen meedoen.
channel-editor-private-text = Alleen leden en rollen die je toelaat, kunnen het zien.

## Permissions page

channel-editor-loading = Laden...
channel-editor-needs-manage-roles = Om te wijzigen wie hier wat mag, heb je ‘Rollen beheren’ nodig.
channel-editor-not-activated = Kanaalmachtigingen horen bij de nieuwe rollen. Stap over in de communityinstellingen, onder Rollen.
channel-editor-synced = Dit kanaal volgt de machtigingen van de categorie. Pas ze daar aan, of stop met synchroniseren om voor dit kanaal eigen machtigingen in te stellen.
channel-editor-synced-held = Dit kanaal volgt de machtigingen van de categorie. Pas ze daar aan, of stop met synchroniseren om voor dit kanaal eigen machtigingen in te stellen. Stoppen verandert regels die boven jouw rollen uitgaan, dus dat kan alleen iemand met een hogere rol.
channel-editor-own = Dit kanaal heeft eigen machtigingen.
channel-editor-own-held = Dit kanaal heeft eigen machtigingen. Synchroniseren vervangt regels die boven jouw rollen uitgaan, dus dat kan alleen iemand met een hogere rol.
channel-editor-stop-sync = Stoppen met synchroniseren
channel-editor-sync = Synchroniseren met categorie
channel-editor-locked = Vergrendeld. Alleen rollen en leden die jij toestaat, kunnen hier berichten plaatsen, reageren of meedoen aan gesprekken.
channel-editor-lock-note = Alleen rollen en leden die jij toestaat, kunnen berichten plaatsen, reageren of meedoen aan gesprekken. Wat anderen versturen, krijgt niemand hier te zien.
channel-editor-unlock = Ontgrendelen
channel-editor-lock-category = Categorie vergrendelen
channel-editor-lock-channel = Kanaal vergrendelen
channel-editor-add = Toevoegen
channel-editor-no-rules = nog geen regels
channel-editor-cant-change = Je kunt deze regels niet wijzigen
channel-editor-category-targets = Kanalen die met deze categorie synchroniseren, volgen deze regels.
channel-editor-targets = Kies voor wie je regels wilt instellen. Wat je niet aanpast, blijft zoals het in de hele community geldt.
channel-editor-for = voor { $target }
channel-editor-roles = Rollen
channel-editor-members = Leden
channel-editor-search-more = Zoek om de andere { $count } te vinden.
channel-editor-no-match = Niemand gevonden voor ‘{ $query }’.
channel-editor-deleted-role = Verwijderde rol
channel-editor-why-support = Hier staan machtigingen bij die jij zelf niet hebt, dus alleen iemand met een hogere rol kan deze regels wijzigen.
channel-editor-why-everyone = Om @everyone hier te wijzigen, moet een van je rollen de machtiging ‘Rollen beheren’ hebben.
channel-editor-why-self = Dit zijn je eigen regels hier, dus alleen iemand met een hogere rol kan ze wijzigen.
channel-editor-why-member = De rol van dit lid is even hoog als die van jou of hoger. Je kunt de regels hier dus wel bekijken, maar niet wijzigen.
channel-editor-why-role = Deze rol staat even hoog als die van jou of hoger. Je kunt de regels hier dus wel bekijken, maar niet wijzigen.

## The save bar and the footer

channel-editor-saving = Opslaan...
channel-editor-save-first = Sla eerst de regels voor { $target } op of zet ze terug
channel-editor-save-first-unnamed = Sla eerst deze regels op of zet ze terug
channel-editor-save-before-closing = Sla je wijzigingen op of zet ze terug voordat je sluit
channel-editor-unsaved = Je hebt niet-opgeslagen wijzigingen
channel-editor-reset = Terugzetten
channel-editor-save = Wijzigingen opslaan
channel-editor-category = Categorie
channel-editor-channel = Kanaal
channel-editor-delete-category = Categorie verwijderen
channel-editor-delete-channel = Kanaal verwijderen

## Placeholders

channel-editor-topic-placeholder = Staat boven aan het kanaal
channel-editor-find-target = Rol of lid zoeken

## Deleting

channel-editor-delete-category-title = Categorie verwijderen
channel-editor-delete-channel-title = Kanaal verwijderen
channel-editor-delete-category-text = <b>{ $name }</b> verwijderen? De kanalen blijven bestaan, zonder categorie.
channel-editor-delete-text-channel-text = <b>#{ $name }</b> verwijderen? Het kanaal verdwijnt voor iedereen, met alle berichten en bestanden.
channel-editor-delete-voice-channel-text = <b>{ $name }</b> verwijderen? Het kanaal verdwijnt voor iedereen, met alle berichten en bestanden.
channel-editor-delete-category-failed = Categorie verwijderen mislukt
channel-editor-delete-channel-failed = Kanaal verwijderen mislukt
