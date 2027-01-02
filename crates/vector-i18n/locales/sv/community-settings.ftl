### sv: machine-drafted, awaiting review by native speakers.

community-settings-page-overview = Översikt

community-settings-page-relays = Reläer

community-settings-page-roles = Roller

community-settings-page-bans = Bannlysningar

community-settings-page-audit = Granskningslogg

community-settings-section-identity = Ikon och namn
    .keys = ikon avatar logga bild namn titel byt namn

community-settings-section-banner = Banner
    .keys = banner omslag sidhuvud bild bakgrund

community-settings-section-description = Beskrivning
    .keys = beskrivning om bio sammanfattning

community-settings-section-system-messages = Systemmeddelanden
    .keys = systemmeddelanden gå med lämna gick med lämnade välkommen kanal

community-settings-section-landing-channel = Startkanal
    .keys = startkanal första börja nya medlemmar regler välkommen verifiera captcha introduktion

community-settings-section-relay-list = Värdreläer
    .keys = reläer servrar värd nätverk nostr

community-settings-section-voice-relays = Röstreläer
    .keys = röstreläer röst iroh samtal ljud

community-settings-section-ban-list = Bannlysta medlemmar
    .keys = bannlysningar bannlysta banna ban häva blockerade borttagna

community-settings-section-audit-list = Granskningslogg
    .keys = granskningslogg logg historik ändringar åtgärder vem när

community-settings-relay-invalid = Det är ingen reläadress.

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

community-settings-remove-banner = Ta bort bannern

community-settings-name = Communityns namn

community-settings-icon-hint = Ikonen visas i sidofältet och vid varje inbjudan. Kvadratiska bilder blir bäst.

community-settings-description-hint = Vad communityn handlar om

community-settings-system-messages = Meddelanden när någon går med eller lämnar

community-settings-system-messages-hint = I en privat kanal syns de bara för medlemmar som kan läsa den.

community-settings-landing = Var nya medlemmar hamnar först

community-settings-landing-hint = Den öppnas först när någon gått med, tills personen väljer en annan kanal.

community-settings-landing-first = Första kanalen de kan läsa

community-settings-system-messages-off = Av

community-settings-auth-tip = Vad AUTH betyder

community-settings-add = Lägg till

community-settings-no-relays = Inga reläer registrerade för den här communityn.

community-settings-iroh-relays = Använder irohs offentliga reläer, som drivs av n0.

community-settings-learn-more = Läs mer

community-settings-relays-lede = Alla meddelanden, kanaler och medlemslistor i communityn finns på de här reläerna, end-to-end-krypterade.

community-settings-relays-hint = Ett nytt relä kontrolleras och får communityns hela historik innan någon flyttar dit, och de gamla reläerna visar medlemmarna vägen.

community-settings-relay-auth = Auth

community-settings-voice-relays-lede = Röstkanaler ansluter via de här reläerna, end-to-end-krypterat. Varje relä ser varifrån deltagarna ansluter.

community-settings-no-matches = Inga träffar.

community-settings-no-bans = Ingen är bannlyst från den här communityn.

community-settings-select-all = Markera alla ({ $count })

community-settings-deselect-all = Avmarkera alla ({ $count })

community-settings-select-matches = Markera träffar ({ $count })

community-settings-deselect-matches = Avmarkera träffar ({ $count })

community-settings-bans-lede = Den som är bannlyst kan inte skriva någonstans i communityn och inte gå med igen förrän bannlysningen hävs.

community-settings-bans-count = { $count } av { $max }

community-settings-unban-all = Häv alla bannlysningar

community-settings-unban = Häv { $count }

community-settings-unbanning = Häver { $count } bannlysningar...

community-settings-selected = { $count ->
    [one] { $count } medlem markerad
   *[other] { $count } medlemmar markerade
}

community-settings-clear = Rensa

community-settings-audit-reading = Läser communityns historik…

community-settings-audit-empty = Inget har hänt här än.

community-settings-show-more = Visa mer

community-settings-audit-compacted = En del av historiken är från före ett nyckelbyte som den här enheten inte var med om och går inte att läsa.

community-settings-sync-report = Synkrapport

community-settings-refresh = Uppdatera

community-settings-audit-lede = Alla ändringar i communityn, signerade av den som gjorde dem.

community-settings-saving-progress = Sparar { $percent } %

community-settings-saving = Sparar...

community-settings-save-before-closing = Spara eller återställ dina ändringar innan du stänger

community-settings-unsaved = Du har osparade ändringar

community-settings-reset = Återställ

community-settings-save = Spara ändringar

community-settings-unnamed = Community

community-settings-report-reading = Läser kontrollplanet…

community-settings-report-flagged = Värt en titt

community-settings-report-full = Hela rapporten

community-settings-report-lede = Så läser den här enheten communityn. Bara versioner och korta ID:n, så det går bra att dela.

community-settings-report-close = Stäng

community-settings-report-copy = Kopiera rapport

community-settings-not-deleted = Inte raderad

community-settings-not-deleted-text = Namnet stämde inte, så inget har ändrats.

community-settings-delete-failed = Det gick inte att radera

community-settings-leave-failed = Det gick inte att lämna

community-settings-auth-title = Det här reläet använder AUTH

community-settings-auth-text = AUTH-reläer kräver att varje app loggar in med sin Nostr-nyckel. Vector loggar in som du, så reläet kan koppla din npub till communityn varje gång du ansluter. Utan AUTH ser reläet bara communityn genom Concords anonyma nycklar.

community-settings-relays-max = Högst { $max } reläer.

community-settings-relays-checking = Kontrollerar de nya reläerna

community-settings-relay-refused = Reläet kan inte ha communityn

community-settings-relay-cant-hold = Communityn kan inte ligga på { $relay }.

community-settings-move-title = Innan communityn flyttas

community-settings-move-text = { $cautions }<br><br>Flytta ändå?

community-settings-move-anyway = Flytta ändå

community-settings-moving = Flyttar till nya reläer

community-settings-moved = Alla följer med communityn till de nya reläerna

community-settings-moved-gaps = Flyttad, med några luckor

community-settings-unban-failed = Det gick inte att häva bannlysningen

community-settings-report-copied = Synkrapporten har kopierats

community-settings-report-unread = Det gick inte att läsa rapporten.

community-settings-audit-unread = Det gick inte att läsa granskningsloggen.

community-settings-caution-throttled = { $relays } bromsade när flera testhändelser kom på kort tid. En community på ett relä som begränsar takten kan tappa inlägg och hamna ur synk när det händer mycket.

community-settings-caution-tor = { $count ->
    [one] { $relays } kan bara nås via Tor. Medlemmar som använder Vector via Standard eller I2P når inte reläet.
   *[other] { $relays } kan bara nås via Tor. Medlemmar som använder Vector via Standard eller I2P når inte reläerna.
}

community-settings-caution-tor-last = { $count ->
    [one] { $relays } kan bara nås via Tor. Medlemmar som använder Vector via Standard eller I2P når inte reläet, och utan något annat relä förlorar de communityn.
   *[other] { $relays } kan bara nås via Tor. Medlemmar som använder Vector via Standard eller I2P når inte reläerna, och utan något annat relä förlorar de communityn.
}

community-settings-caution-i2p = { $count ->
    [one] { $relays } kan bara nås via I2P. Medlemmar som använder Vector via Standard eller Tor når inte reläet.
   *[other] { $relays } kan bara nås via I2P. Medlemmar som använder Vector via Standard eller Tor når inte reläerna.
}

community-settings-caution-i2p-last = { $count ->
    [one] { $relays } kan bara nås via I2P. Medlemmar som använder Vector via Standard eller Tor når inte reläet, och utan något annat relä förlorar de communityn.
   *[other] { $relays } kan bara nås via I2P. Medlemmar som använder Vector via Standard eller Tor når inte reläerna, och utan något annat relä förlorar de communityn.
}

community-art-upload-stopped = Uppladdningen stannade

community-art-icon-failed = Det gick inte att uppdatera ikonen

community-art-pick-icon = Välj communityikon

community-art-pick-image = Välj bild

community-art-unreadable = Det gick inte att läsa bilden
