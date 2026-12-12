### nl: machine-drafted, awaiting review by native speakers.

## Pages

channel-editor-page-overview = Overzicht
channel-editor-page-permissions = Machtigingen

## Sections inside the pages.

channel-editor-section-name = Naam
    .keys = naam hernoemen titel name rename title
channel-editor-section-topic = Onderwerp
    .keys = onderwerp beschrijving over topic description about
channel-editor-section-view = Opent als
    .keys = weergave tekst spraak opent view text voice opens
channel-editor-section-private = Privacy
    .keys = privé privacy openbaar verborgen sleutel private public hidden key
channel-editor-section-timer = Zelfvernietigingstimer
    .keys = zelfvernietiging timer verdwijnen verlopen vervallen tijdelijk verwijderen self destruct disappearing expire expiry ephemeral delete
channel-editor-section-sync = Categoriesynchronisatie
    .keys = synchroniseren categorie overnemen sync category inherit
channel-editor-section-lock = Vergrendeling
    .keys = vergrendelen slot spam alleen lezen mededelingen lock lockdown locked read only announcements
channel-editor-section-targets = Rollen en leden
    .keys = rollen leden iedereen overschrijven wie roles members everyone overwrite who
channel-editor-section-perm-channel = Kanaal
    .keys = bekijken verzenden draden bestanden bijvoegen reacties geschiedenis berichten beheren verbergen view send threads attach files reactions history manage messages hide
channel-editor-section-perm-voice = Spraak
    .keys = verbinden spreken video prioriteit dempen geluid uitschakelen verplaatsen time-out connect speak priority mute deafen move timeout

## Permissions. Each has a name and, in .desc, what it allows.

channel-editor-perm-view = Kanaal bekijken
    .desc = Het kanaal zien en lezen. De sleutel van een privékanaal volgt hieruit.
channel-editor-perm-send = Berichten versturen
    .desc = Hier berichten plaatsen. Zonder dit voor @everyone kunnen alleen de mensen die je toestaat berichten plaatsen.
channel-editor-perm-threads = Versturen in draden
    .desc = Antwoorden binnen een draad.
channel-editor-perm-attach = Bestanden bijvoegen
    .desc = Afbeeldingen, video's en bestanden delen.
channel-editor-perm-react = Reacties toevoegen
    .desc = Reageren op berichten.
channel-editor-perm-history = Berichtgeschiedenis lezen
    .desc = Lezen wat er is gezegd voordat ze het kanaal konden zien.
channel-editor-perm-manage = Berichten beheren
    .desc = Berichten van leden onder hen hier verbergen.
channel-editor-perm-connect = Verbinden
    .desc = Deelnemen aan het gesprek van het kanaal.
channel-editor-perm-speak = Spreken
    .desc = Gehoord worden in het gesprek.
channel-editor-perm-video = Video
    .desc = Een camera of een scherm delen.
channel-editor-perm-priority = Voorrangsspreker
    .desc = Anderen zachter zetten tijdens het spreken.
channel-editor-perm-mute = Leden dempen
    .desc = Anderen in het gesprek dempen.
channel-editor-perm-deafen = Geluid van leden uitschakelen
    .desc = Voorkomen dat anderen het gesprek horen.
channel-editor-perm-move = Leden verplaatsen
    .desc = Anderen tussen gesprekken verplaatsen.
channel-editor-perm-timeout = Leden een time-out geven
    .desc = Leden onder hen hier een time-out geven.
channel-editor-perm-closed = Een privékanaal is alleen toegankelijk voor de rollen en leden die je toestaat.

## Overview

channel-editor-view-chat = Tekst
    .desc = Eerst de berichten.
channel-editor-view-voice = Spraak
    .desc = Opent het gesprek, met de chat ernaast.
channel-editor-category-name = Categorienaam
channel-editor-channel-name = Kanaalnaam
channel-editor-topic-hint = Waar dit kanaal voor is
channel-editor-timer-lede = Nieuwe berichten hier worden na deze tijd voor iedereen verwijderd, op elk apparaat en op relays. Leden kunnen voor hun eigen berichten een kortere timer kiezen. Wijzigingen gelden alleen voor nieuwe berichten.
channel-editor-timer-lede-category = Nieuwe berichten in de kanalen van deze categorie worden na deze tijd voor iedereen verwijderd, tenzij een kanaal een eigen timer instelt.
channel-editor-timer-inherit = Categorie ({ $duration })
channel-editor-timer-inherit-off = Categorie (uit)
channel-editor-timer-off = Uit
channel-editor-opens-as-lede = Hoe de client van een lid het kanaal opent. Het verandert niets aan wie wat kan doen.
channel-editor-private = Privékanaal
channel-editor-private-voice = Alleen leden en rollen die je toelaat kunnen deelnemen.
channel-editor-private-text = Alleen leden en rollen die je toelaat kunnen het zien.

## Permissions page

channel-editor-loading = Laden...
channel-editor-needs-manage-roles = Wijzigen wie hier wat mag, vereist Rollen beheren.
channel-editor-not-activated = Kanaalmachtigingen horen bij de nieuwe rollen. Schakel er in de communityinstellingen onder Rollen naar over.
channel-editor-synced = Dit kanaal volgt de machtigingen van zijn categorie. Bewerk ze via de categorie, of stop met synchroniseren om eigen machtigingen in te stellen.
channel-editor-synced-held = Dit kanaal volgt de machtigingen van zijn categorie. Bewerk ze via de categorie, of stop met synchroniseren om eigen machtigingen in te stellen. Stoppen zou regels wijzigen die boven je rollen zijn ingesteld, dus alleen iemand boven jou kan dat.
channel-editor-own = Dit kanaal stelt zijn eigen machtigingen in.
channel-editor-own-held = Dit kanaal stelt zijn eigen machtigingen in. Synchroniseren zou regels vervangen die boven je rollen zijn ingesteld, dus alleen iemand boven jou kan dat.
channel-editor-stop-sync = Stoppen met synchroniseren
channel-editor-sync = Synchroniseren met de categorie
channel-editor-locked = Vergrendeld. Alleen de rollen en leden die je toestaat kunnen hier berichten plaatsen, reageren of deelnemen aan gesprekken.
channel-editor-lock-note = Alleen de rollen en leden die je toestaat kunnen berichten plaatsen, reageren of deelnemen aan gesprekken, en wat anderen versturen bereikt de lezers niet.
channel-editor-unlock = Ontgrendelen
channel-editor-lock-category = Categorie vergrendelen
channel-editor-lock-channel = Kanaal vergrendelen
channel-editor-add = Toevoegen
channel-editor-no-rules = nog geen regels
channel-editor-cant-change = Je kunt deze regels niet wijzigen
channel-editor-category-targets = Kanalen die met deze categorie zijn gesynchroniseerd, volgen deze regels.
channel-editor-targets = Kies voor wie je regels instelt. Wat je ongemoeid laat, volgt wat ze in de hele community hebben.
channel-editor-for = voor { $target }
channel-editor-roles = Rollen
channel-editor-members = Leden
channel-editor-search-more = Zoek om de andere { $count } te vinden.
channel-editor-no-match = Niemand komt overeen met "{ $query }".
channel-editor-deleted-role = Verwijderde rol
channel-editor-why-support = De regels hier bevatten machtigingen die je rollen je niet geven, dus alleen iemand boven jou kan ze wijzigen.
channel-editor-why-everyone = Het wijzigen van @everyone hier vereist Rollen beheren via een van je rollen.
channel-editor-why-self = Dit zijn je eigen regels hier, dus alleen iemand boven jou kan ze wijzigen.
channel-editor-why-member = Dit lid heeft een rol op of boven die van jou, dus je kunt hun regels hier zien maar niet wijzigen.
channel-editor-why-role = Deze rol staat op of boven je eigen rol, dus je kunt de regels hier zien maar niet wijzigen.

## The save bar and the footer

channel-editor-saving = Opslaan...
channel-editor-save-first = Sla de regels voor { $target } eerst op of zet ze terug
channel-editor-save-first-unnamed = Sla de regels voor dit doel eerst op of zet ze terug
channel-editor-save-before-closing = Sla je wijzigingen op of zet ze terug voor het sluiten
channel-editor-unsaved = Je hebt niet-opgeslagen wijzigingen
channel-editor-reset = Terugzetten
channel-editor-save = Wijzigingen opslaan
channel-editor-category = Categorie
channel-editor-channel = Kanaal
channel-editor-delete-category = Categorie verwijderen
channel-editor-delete-channel = Kanaal verwijderen

## Placeholders

channel-editor-topic-placeholder = Getoond bovenaan het kanaal
channel-editor-find-target = Zoek een rol of lid

## Deleting

channel-editor-delete-category-title = Categorie verwijderen
channel-editor-delete-channel-title = Kanaal verwijderen
channel-editor-delete-category-text = <b>{ $name }</b> verwijderen? De kanalen blijven bestaan, zonder categorie.
channel-editor-delete-text-channel-text = <b>#{ $name }</b> verwijderen? Het wordt voor iedereen verwijderd, met alle berichten en bestanden.
channel-editor-delete-voice-channel-text = <b>{ $name }</b> verwijderen? Het wordt voor iedereen verwijderd, met alle berichten en bestanden.
channel-editor-delete-category-failed = Kon de categorie niet verwijderen
channel-editor-delete-channel-failed = Kon het kanaal niet verwijderen
