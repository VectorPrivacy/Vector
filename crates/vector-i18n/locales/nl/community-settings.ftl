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
    .keys = systeemberichten systeem lid toegetreden vertrokken welkom kanaal join leave welcome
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
community-settings-icon-hint = Het pictogram verschijnt op de balk en naast elke uitnodiging. Vierkante afbeeldingen worden het best bijgesneden.
community-settings-description-hint = Waar deze community over gaat
community-settings-system-messages = Berichten over toetreden en vertrekken
community-settings-system-messages-hint = In een privékanaal zien alleen de leden die het kunnen lezen ze.
community-settings-landing = Waar nieuwe leden beginnen
community-settings-landing-hint = Dit opent als eerste na het toetreden, tot ze een ander kanaal kiezen.
community-settings-landing-first = Eerste kanaal dat ze kunnen lezen
community-settings-system-messages-off = Uit

## Relays

community-settings-auth-tip = Wat AUTH betekent
community-settings-add = Toevoegen
community-settings-no-relays = Geen relays vastgelegd voor deze community.
community-settings-iroh-relays = Gebruikt de openbare relays van iroh, beheerd door n0.
community-settings-learn-more = Meer informatie
community-settings-relays-lede = Elk bericht, kanaal en ledenlijst in deze community staat op deze relays, end-to-end versleuteld.
community-settings-relays-hint = Een nieuwe relay wordt gecontroleerd en krijgt de hele geschiedenis van deze community voordat iemand ernaartoe verhuist, en de oude relays vertellen leden waar iedereen heen is gegaan.
community-settings-relay-auth = Auth
community-settings-voice-relays-lede = Spraakkanalen maken verbinding via deze relays, end-to-end versleuteld. Elke relay ziet waar bellers vandaan verbinden.

## Bans

community-settings-no-matches = Geen resultaten.
community-settings-no-bans = Niemand is gebannen uit deze community.
community-settings-select-all = Alles selecteren ({ $count })
community-settings-deselect-all = Alles deselecteren ({ $count })
community-settings-select-matches = Resultaten selecteren ({ $count })
community-settings-deselect-matches = Resultaten deselecteren ({ $count })
community-settings-bans-lede = Een gebannen persoon wordt overal in deze community het zwijgen opgelegd en kan niet opnieuw toetreden tot de ban is opgeheven.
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
community-settings-audit-compacted = Een deel van de geschiedenis van vóór een sleutelrotatie die dit apparaat niet heeft meegemaakt, kan niet worden teruggelezen.
community-settings-sync-report = Synchronisatierapport
community-settings-refresh = Vernieuwen
community-settings-audit-lede = Elke wijziging aan deze community, ondertekend door wie haar maakte.

## The save bar

community-settings-saving-progress = Opslaan { $percent }%
community-settings-saving = Opslaan...
community-settings-save-before-closing = Sla je wijzigingen op of zet ze terug voordat je sluit
community-settings-unsaved = Je hebt niet-opgeslagen wijzigingen
community-settings-reset = Terugzetten
community-settings-save = Wijzigingen opslaan

community-settings-unnamed = Community

## Sync Report

community-settings-report-reading = Het controlevlak lezen…
community-settings-report-flagged = Het bekijken waard
community-settings-report-full = Volledig rapport
community-settings-report-lede = Hoe dit apparaat de community leest. Alleen versies en korte ID's, veilig om te delen.
community-settings-report-close = Sluiten
community-settings-report-copy = Rapport kopiëren

## Leaving or deleting a community

community-settings-not-deleted = Niet verwijderd
community-settings-not-deleted-text = De naam kwam niet overeen, dus er is niets gewijzigd.
community-settings-delete-failed = Verwijderen mislukt
community-settings-leave-failed = Verlaten mislukt

## Relays

community-settings-auth-title = Deze relay gebruikt AUTH
community-settings-auth-text = AUTH-relays vragen elke app om in te loggen met de Nostr-sleutel. Vector logt in als jij, dus de relay kan je npub bij elke verbinding aan deze community koppelen. Zonder AUTH ziet de relay deze community alleen via de anonieme sleutels van Concord.

    Gebruik relays zonder AUTH voor snellere verbindingen en meer privacy.
community-settings-relays-max = Maximaal { $max } relays.
community-settings-relays-checking = De nieuwe relays controleren
community-settings-relay-refused = Deze relay kan de community niet hosten
community-settings-relay-cant-hold = { $relay } kan deze community niet bevatten.
community-settings-move-title = Voordat deze community verhuist
community-settings-move-text = { $cautions }<br><br>Toch verhuizen?
community-settings-move-anyway = Toch verhuizen
community-settings-moving = Verhuizen naar nieuwe relays
community-settings-moved = Iedereen volgt de community naar de nieuwe relays
community-settings-moved-gaps = Verhuisd, met enkele hiaten
community-settings-unban-failed = Ban opheffen mislukt
community-settings-report-copied = Synchronisatierapport gekopieerd
community-settings-report-unread = Het rapport kon niet worden gelezen.
community-settings-audit-unread = Het auditlogboek kon niet worden gelezen.

## Cautions

community-settings-caution-throttled = { $relays } vertraagde een korte reeks testgebeurtenissen. Een community op een relay met snelheidslimiet kan berichten kwijtraken en uit de pas lopen als het druk is.
community-settings-caution-tor = { $count ->
    [one] { $relays } is alleen bereikbaar via Tor. Leden die Vector via Standaard of I2P gebruiken, bereiken deze niet.
   *[other] { $relays } zijn alleen bereikbaar via Tor. Leden die Vector via Standaard of I2P gebruiken, bereiken deze niet.
}
community-settings-caution-tor-last = { $count ->
    [one] { $relays } is alleen bereikbaar via Tor. Leden die Vector via Standaard of I2P gebruiken, bereiken deze niet en zonder andere relay zouden ze deze community kwijtraken.
   *[other] { $relays } zijn alleen bereikbaar via Tor. Leden die Vector via Standaard of I2P gebruiken, bereiken deze niet en zonder andere relay zouden ze deze community kwijtraken.
}
community-settings-caution-i2p = { $count ->
    [one] { $relays } is alleen bereikbaar via I2P. Leden die Vector via Standaard of Tor gebruiken, bereiken deze niet.
   *[other] { $relays } zijn alleen bereikbaar via I2P. Leden die Vector via Standaard of Tor gebruiken, bereiken deze niet.
}
community-settings-caution-i2p-last = { $count ->
    [one] { $relays } is alleen bereikbaar via I2P. Leden die Vector via Standaard of Tor gebruiken, bereiken deze niet en zonder andere relay zouden ze deze community kwijtraken.
   *[other] { $relays } zijn alleen bereikbaar via I2P. Leden die Vector via Standaard of Tor gebruiken, bereiken deze niet en zonder andere relay zouden ze deze community kwijtraken.
}

## Changing a community's icon or banner

community-art-upload-stopped = De upload is gestopt
community-art-icon-failed = Pictogram bijwerken mislukt
community-art-pick-icon = Communitypictogram kiezen
community-art-pick-image = Afbeelding kiezen
community-art-unreadable = Die afbeelding kon niet worden gelezen
