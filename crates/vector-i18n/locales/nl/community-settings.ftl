### nl: machine-drafted, awaiting review by native speakers.

## Pages

community-settings-page-overview = Overzicht
community-settings-page-relays = Relays
community-settings-page-roles = Rollen
community-settings-page-bans = Bans
community-settings-page-audit = Auditlogboek

## Sections

community-settings-section-identity = Pictogram en naam
    .keys = pictogram icoon avatar logo afbeelding foto naam titel hernoemen icon name rename
community-settings-section-banner = Banner
    .keys = banner omslag header kop achtergrond afbeelding foto cover
community-settings-section-description = Beschrijving
    .keys = beschrijving over bio samenvatting description about
community-settings-section-system-messages = Systeemberichten
    .keys = systeemberichten systeem lid lid geworden vertrokken welkom kanaal join leave welcome
community-settings-section-landing-channel = Startkanaal
    .keys = startkanaal start eerste nieuwe leden regels welkom verifiëren captcha onboarding landing
community-settings-section-relay-list = Hostingrelays
    .keys = relays servers hosting netwerk nostr
community-settings-section-voice-relays = Spraakrelays
    .keys = spraakrelays spraak relays iroh gesprekken audio voice calls
community-settings-section-ban-list = Gebannen leden
    .keys = bans banlijst gebannen verbannen geblokkeerd verwijderd ban opheffen unban
community-settings-section-audit-list = Auditlogboek
    .keys = auditlogboek audit log geschiedenis wijzigingen acties wie wanneer overzicht

## Checking a relay address as it's added

community-settings-relay-invalid = Dat is geen relayadres.
community-settings-relay-scheme = Gebruik wss://, of ws:// voor een .onion- of .i2p-adres.
community-settings-relay-listed = Die relay staat al in de lijst.
community-settings-voice-relay-scheme = Een spraakrelay is een https://-adres.
community-settings-voice-relays-max = { $count ->
    [one] Maximaal { $count } spraakrelay.
   *[other] Maximaal { $count } spraakrelays.
}

## Overview

community-settings-new = Nieuw
community-settings-add-banner = Banner toevoegen
community-settings-no-banner = Geen banner
community-settings-change-icon = Pictogram wijzigen
community-settings-change-banner = Banner wijzigen
community-settings-remove = Verwijderen
community-settings-remove-banner = Banner verwijderen
community-settings-name = Communitynaam
community-settings-icon-hint = Het pictogram staat in de zijbalk en bij elke uitnodiging. Een vierkante afbeelding werkt het best.
community-settings-description-hint = Waar deze community over gaat
community-settings-system-messages = Berichten over komen en gaan
community-settings-system-messages-hint = In een privékanaal zien alleen leden met toegang ze.
community-settings-landing = Waar nieuwe leden beginnen
community-settings-landing-hint = Dit kanaal opent als eerste voor nieuwe leden, tot ze een ander kanaal kiezen.
community-settings-landing-first = Eerste kanaal dat ze kunnen lezen
community-settings-system-messages-off = Uit

## Relays

community-settings-auth-tip = Wat AUTH betekent
community-settings-add = Toevoegen
community-settings-no-relays = Van deze community zijn geen relays bekend.
community-settings-iroh-relays = Gebruikt de openbare relays van iroh, beheerd door n0.
community-settings-learn-more = Meer informatie
community-settings-relays-lede = Alle berichten, kanalen en ledenlijsten van deze community staan op deze relays, end-to-end versleuteld.
community-settings-relays-hint = Een nieuwe relay wordt eerst gecontroleerd en krijgt de volledige geschiedenis van deze community. Pas daarna verhuist iedereen, en de oude relays wijzen leden de weg.
community-settings-relay-auth = Auth
community-settings-voice-relays-lede = Spraakkanalen lopen via deze relays, end-to-end versleuteld. Elke relay ziet vanaf welk adres bellers verbinding maken.

## Bans

community-settings-no-matches = Geen resultaten.
community-settings-no-bans = Er is niemand gebannen uit deze community.
community-settings-select-all = Alles selecteren ({ $count })
community-settings-deselect-all = Selectie opheffen ({ $count })
community-settings-select-matches = Resultaten selecteren ({ $count })
community-settings-deselect-matches = Resultaten uit selectie halen ({ $count })
community-settings-bans-lede = Een gebannen lid kan nergens in deze community iets zeggen en kan niet opnieuw lid worden zolang de ban geldt.
community-settings-bans-count = { $count } van { $max }
community-settings-unban-all = Alle bans opheffen
community-settings-unban = { $count } bans opheffen
community-settings-unbanning = { $count } bans opheffen...
community-settings-selected = { $count ->
    [one] { $count } lid geselecteerd
   *[other] { $count } leden geselecteerd
}
community-settings-clear = Wissen

## Audit Log

community-settings-audit-reading = De geschiedenis van deze community lezen…
community-settings-audit-empty = Hier is nog niets gebeurd.
community-settings-show-more = Meer tonen
community-settings-audit-compacted = Een deel van de geschiedenis dateert van voordat de sleutels werden vernieuwd en is op dit apparaat niet meer te lezen.
community-settings-sync-report = Synchronisatierapport
community-settings-refresh = Vernieuwen
community-settings-audit-lede = Elke wijziging in deze community, ondertekend door wie die heeft gemaakt.

## The save bar

community-settings-saving-progress = Opslaan { $percent }%
community-settings-saving = Opslaan...
community-settings-save-before-closing = Sla je wijzigingen op of zet ze terug voordat je sluit
community-settings-unsaved = Je hebt niet-opgeslagen wijzigingen
community-settings-reset = Terugzetten
community-settings-save = Wijzigingen opslaan

community-settings-unnamed = Community

## Sync Report

community-settings-report-reading = Communitygegevens lezen…
community-settings-report-flagged = Let hierop
community-settings-report-full = Volledig rapport
community-settings-report-lede = Hoe dit apparaat de community ziet. Er staan alleen versies en korte ID's in, dus je kunt het veilig delen.
community-settings-report-close = Sluiten
community-settings-report-copy = Rapport kopiëren

## Leaving or deleting a community

community-settings-not-deleted = Niet verwijderd
community-settings-not-deleted-text = De naam klopte niet, dus er is niets gewijzigd.
community-settings-delete-failed = Verwijderen mislukt
community-settings-leave-failed = Verlaten mislukt

## Relays

community-settings-auth-title = Deze relay gebruikt AUTH
community-settings-auth-text = Bij AUTH-relays moet elke app inloggen met een Nostr-sleutel. Vector logt in met die van jou, dus de relay kan je npub bij elke verbinding aan deze community koppelen. Zonder AUTH ziet de relay alleen de anonieme sleutels van Concord.

    Gebruik relays zonder AUTH voor snellere verbindingen en meer privacy.
community-settings-relays-max = Maximaal { $max } relays.
community-settings-relays-checking = Nieuwe relays controleren
community-settings-relay-refused = Deze relay is niet geschikt voor de community
community-settings-relay-cant-hold = { $relay } is niet geschikt voor deze community.
community-settings-move-title = Voordat deze community verhuist
community-settings-move-text = { $cautions }<br><br>Toch verhuizen?
community-settings-move-anyway = Toch verhuizen
community-settings-moving = Verhuizen naar nieuwe relays
community-settings-moved = Iedereen verhuist mee naar de nieuwe relays
community-settings-moved-gaps = Verhuisd, maar er ontbreekt nog iets
community-settings-unban-failed = Ban opheffen mislukt
community-settings-report-copied = Synchronisatierapport gekopieerd
community-settings-report-unread = Kan het rapport niet lezen.
community-settings-audit-unread = Kan het auditlogboek niet lezen.

## Cautions

community-settings-caution-throttled = { $relays }: een korte reeks testberichten werd afgeremd. Op een relay met zo'n limiet kunnen op drukke momenten berichten wegvallen en kan de community achterlopen.
community-settings-caution-tor = { $count ->
    [one] { $relays } is alleen bereikbaar via Tor. Leden die Vector via Standaard of I2P gebruiken, kunnen er niet bij.
   *[other] { $relays } zijn alleen bereikbaar via Tor. Leden die Vector via Standaard of I2P gebruiken, kunnen er niet bij.
}
community-settings-caution-tor-last = { $count ->
    [one] { $relays } is alleen bereikbaar via Tor. Leden die Vector via Standaard of I2P gebruiken, kunnen er niet bij. Zonder andere relay raken zij deze community kwijt.
   *[other] { $relays } zijn alleen bereikbaar via Tor. Leden die Vector via Standaard of I2P gebruiken, kunnen er niet bij. Zonder andere relay raken zij deze community kwijt.
}
community-settings-caution-i2p = { $count ->
    [one] { $relays } is alleen bereikbaar via I2P. Leden die Vector via Standaard of Tor gebruiken, kunnen er niet bij.
   *[other] { $relays } zijn alleen bereikbaar via I2P. Leden die Vector via Standaard of Tor gebruiken, kunnen er niet bij.
}
community-settings-caution-i2p-last = { $count ->
    [one] { $relays } is alleen bereikbaar via I2P. Leden die Vector via Standaard of Tor gebruiken, kunnen er niet bij. Zonder andere relay raken zij deze community kwijt.
   *[other] { $relays } zijn alleen bereikbaar via I2P. Leden die Vector via Standaard of Tor gebruiken, kunnen er niet bij. Zonder andere relay raken zij deze community kwijt.
}

## Changing a community's icon or banner

community-art-upload-stopped = De upload is gestopt
community-art-icon-failed = Pictogram bijwerken mislukt
community-art-pick-icon = Communitypictogram kiezen
community-art-pick-image = Afbeelding kiezen
community-art-unreadable = Kan die afbeelding niet lezen
