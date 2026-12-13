### sv: machine-drafted, awaiting review by native speakers.

community-settings-page-overview = Översikt

community-settings-page-relays = Reläer

community-settings-page-roles = Roller

community-settings-page-bans = Bannlysningar

community-settings-page-audit = Granskningslogg

community-settings-section-identity = Ikon och namn
    .keys = ikon avatar logga bild namn titel byt namn

community-settings-section-banner = Banner
    .keys = banner omslag rubrik bild bakgrund

community-settings-section-description = Beskrivning
    .keys = beskrivning om bio sammanfattning

community-settings-section-system-messages = Systemmeddelanden
    .keys = systemmeddelanden gå med lämna anslöt lämnade välkomst kanal

community-settings-section-landing-channel = Startkanal
    .keys = startkanal första start nya medlemmar regler välkomst verifiera captcha introduktion

community-settings-section-relay-list = Värdreläer
    .keys = reläer servrar värd nätverk nostr

community-settings-section-voice-relays = Röstreläer
    .keys = röstreläer röst iroh samtal ljud

community-settings-section-ban-list = Bannlysta medlemmar
    .keys = bannlysningar bannlysta häv blockerade borttagna

community-settings-section-audit-list = Granskningslogg
    .keys = granskning logg historik ändringar åtgärder vem när register

community-settings-relay-invalid = Det där är ingen reläadress.

community-settings-relay-scheme = Använd wss://, eller ws:// för en .onion- eller .i2p-adress.

community-settings-relay-listed = Det reläet finns redan i listan.

community-settings-voice-relay-scheme = Ett röstrelä är en https://-adress.

community-settings-voice-relays-max = { $count ->
    [one] Högst { $count } röstrelä.
   *[other] Högst { $count } röstreläer.
}

community-settings-new = Ny

community-settings-add-banner = Lägg till en banner

community-settings-no-banner = Ingen banner

community-settings-change-icon = Byt ikon

community-settings-change-banner = Byt banner

community-settings-remove = Ta bort

community-settings-remove-banner = Ta bort banner

community-settings-name = Communityns namn

community-settings-icon-hint = Ikonen visas i sidofältet och vid varje inbjudan. Kvadratiska bilder beskärs bäst.

community-settings-description-hint = Vad den här communityn handlar om

community-settings-system-messages = Meddelanden om att gå med och lämna

community-settings-system-messages-hint = I en privat kanal ser bara de medlemmar som kan läsa den dem.

community-settings-landing = Var nya medlemmar börjar

community-settings-landing-hint = Den öppnas först efter att de gått med, tills de väljer en annan kanal.

community-settings-landing-first = Första kanalen de kan läsa

community-settings-system-messages-off = Av

community-settings-auth-tip = Vad AUTH betyder

community-settings-add = Lägg till

community-settings-no-relays = Inga reläer registrerade för den här communityn.

community-settings-iroh-relays = Använder irohs publika reläer, drivna av n0.

community-settings-learn-more = Läs mer

community-settings-relays-lede = Varje meddelande, kanal och medlemslista i den här communityn finns på de här reläerna, end-to-end-krypterat.

community-settings-relays-hint = Ett nytt relä kontrolleras och får communityns hela historik innan någon flyttar dit, och de gamla reläerna berättar för medlemmarna vart alla tog vägen.

community-settings-relay-auth = Auth

community-settings-voice-relays-lede = Röstkanaler ansluter via de här reläerna, end-to-end-krypterat. Varje relä ser varifrån de som ringer ansluter.

community-settings-no-matches = Inga träffar.

community-settings-no-bans = Ingen är bannlyst från den här communityn.

community-settings-select-all = Markera alla ({ $count })

community-settings-deselect-all = Avmarkera alla ({ $count })

community-settings-select-matches = Markera träffar ({ $count })

community-settings-deselect-matches = Avmarkera träffar ({ $count })

community-settings-bans-lede = En bannlyst medlem tystas överallt i den här communityn och kan inte gå med igen förrän bannlysningen hävs.

community-settings-bans-count = { $count } av { $max }

community-settings-unban-all = Häv alla bannlysningar

community-settings-unban = Häv bannlysning för { $count }

community-settings-unbanning = Häver bannlysning för { $count }...

community-settings-selected = { $count ->
    [one] { $count } medlem markerad
   *[other] { $count } medlemmar markerade
}

community-settings-clear = Rensa

community-settings-audit-reading = Läser communityns historik…

community-settings-audit-empty = Inget har hänt här än.

community-settings-show-more = Visa mer

community-settings-audit-compacted = Viss historik från före en nyckelrotation som den här enheten inte var med om kan inte läsas tillbaka.

community-settings-sync-report = Synkrapport

community-settings-refresh = Uppdatera

community-settings-audit-lede = Varje ändring i den här communityn, signerad av den som gjorde den.

community-settings-saving-progress = Sparar { $percent } %

community-settings-saving = Sparar...

community-settings-save-before-closing = Spara eller återställ dina ändringar innan du stänger

community-settings-unsaved = Du har osparade ändringar

community-settings-reset = Återställ

community-settings-save = Spara ändringar

community-settings-unnamed = Community

community-settings-report-reading = Läser kontrollplanet…

community-settings-report-flagged = Värt att titta på

community-settings-report-full = Hela rapporten

community-settings-report-lede = Hur den här enheten läser communityn. Bara versioner och korta ID:n, säkert att dela.

community-settings-report-close = Stäng

community-settings-report-copy = Kopiera rapport

community-settings-not-deleted = Inte borttagen

community-settings-not-deleted-text = Namnet stämde inte, så inget ändrades.

community-settings-delete-failed = Det gick inte att ta bort

community-settings-leave-failed = Det gick inte att lämna

community-settings-auth-title = Det här reläet använder AUTH

community-settings-auth-text = AUTH-reläer ber varje app att logga in med sin Nostr-nyckel. Vector loggar in som du, så reläet kan koppla din npub till den här communityn varje gång du ansluter. Utan AUTH ser reläet den här communityn bara genom Concords anonyma nycklar.
    För snabbare anslutningar och mer integritet, använd reläer utan AUTH.

community-settings-relays-max = Högst { $max } reläer.

community-settings-relays-checking = Kontrollerar de nya reläerna

community-settings-relay-refused = Det här reläet kan inte vara värd för communityn

community-settings-relay-cant-hold = { $relay } kan inte hysa den här communityn.

community-settings-move-title = Innan communityn flyttas

community-settings-move-text = { $cautions }<br><br>Flytta ändå?

community-settings-move-anyway = Flytta ändå

community-settings-moving = Flyttar till nya reläer

community-settings-moved = Alla följer med communityn till dess nya reläer

community-settings-moved-gaps = Flyttad, med några luckor

community-settings-unban-failed = Det gick inte att häva bannlysningen

community-settings-report-copied = Synkrapport kopierad

community-settings-report-unread = Rapporten kunde inte läsas.

community-settings-audit-unread = Granskningsloggen kunde inte läsas.

community-settings-caution-throttled = { $relays } saktade ner en kort ström av testhändelser. En community på ett relä med hastighetsbegränsning kan tappa inlägg och hamna ur synk när det är mycket aktivitet.

community-settings-caution-tor = { $count ->
    [one] { $relays } kan bara nås via Tor. Medlemmar som använder Vector via Standard eller I2P når det inte.
   *[other] { $relays } kan bara nås via Tor. Medlemmar som använder Vector via Standard eller I2P når dem inte.
}

community-settings-caution-tor-last = { $count ->
    [one] { $relays } kan bara nås via Tor. Medlemmar som använder Vector via Standard eller I2P når det inte, och utan något annat relä kvar förlorar de den här communityn.
   *[other] { $relays } kan bara nås via Tor. Medlemmar som använder Vector via Standard eller I2P når dem inte, och utan något annat relä kvar förlorar de den här communityn.
}

community-settings-caution-i2p = { $count ->
    [one] { $relays } kan bara nås via I2P. Medlemmar som använder Vector via Standard eller Tor når det inte.
   *[other] { $relays } kan bara nås via I2P. Medlemmar som använder Vector via Standard eller Tor når dem inte.
}

community-settings-caution-i2p-last = { $count ->
    [one] { $relays } kan bara nås via I2P. Medlemmar som använder Vector via Standard eller Tor når det inte, och utan något annat relä kvar förlorar de den här communityn.
   *[other] { $relays } kan bara nås via I2P. Medlemmar som använder Vector via Standard eller Tor når dem inte, och utan något annat relä kvar förlorar de den här communityn.
}

community-art-upload-stopped = Uppladdningen stoppades

community-art-icon-failed = Det gick inte att uppdatera ikonen

community-art-pick-icon = Välj communityikon

community-art-pick-image = Välj bild

community-art-unreadable = Den bilden kunde inte läsas
