### nn: machine-drafted, awaiting review by native speakers.

community-settings-page-overview = Oversikt

community-settings-page-relays = Relé

community-settings-page-roles = Roller

community-settings-page-bans = Utestengingar

community-settings-page-audit = Handlingslogg

community-settings-section-identity = Ikon og namn
    .keys = ikon avatar profilbilete logo bilete namn tittel endre namn

community-settings-section-banner = Banner
    .keys = banner omslag topp bakgrunn bilete

community-settings-section-description = Skildring
    .keys = skildring omtale om samandrag

community-settings-section-system-messages = Systemmeldingar
    .keys = system meldingar bli med forlate komen gått velkomen kanal

community-settings-section-landing-channel = Startkanal
    .keys = startkanal første start nye medlemer reglar velkomst stadfesting captcha introduksjon

community-settings-section-relay-list = Vertsrelé
    .keys = relé tenarar server vert nettverk nostr

community-settings-section-voice-relays = Talerelé
    .keys = tale relé iroh samtalar lyd

community-settings-section-ban-list = Utestengde medlemer
    .keys = utestenging utestengde ban opphev blokkert fjerna

community-settings-section-audit-list = Handlingslogg
    .keys = handlingslogg logg historikk endringar handlingar kven når oversikt audit

community-settings-relay-invalid = Dette er ikkje ei reléadresse.

community-settings-relay-scheme = Bruk wss://, eller ws:// for ei .onion- eller .i2p-adresse.

community-settings-relay-listed = Dette reléet står alt på lista.

community-settings-voice-relay-scheme = Eit talerelé har ei https://-adresse.

community-settings-voice-relays-max = { $count ->
    [one] Høgst { $count } talerelé.
   *[other] Høgst { $count } talerelé.
}

community-settings-new = Ny

community-settings-add-banner = Legg til eit banner

community-settings-no-banner = Ikkje noko banner

community-settings-change-icon = Byt ikon

community-settings-change-banner = Byt banner

community-settings-remove = Fjern

community-settings-remove-banner = Fjern banneret

community-settings-name = Namn på fellesskapet

community-settings-icon-hint = Ikonet blir vist i sidefeltet og ved kvar invitasjon. Kvadratiske bilete passar best.

community-settings-description-hint = Kva dette fellesskapet handlar om

community-settings-system-messages = Meldingar om kven som kjem og går

community-settings-system-messages-hint = I ein privat kanal er det berre medlemene som kan lese kanalen, som ser dei.

community-settings-landing = Der nye medlemer startar

community-settings-landing-hint = Denne kanalen opnar seg først når nokon blir med, fram til dei vel ein annan.

community-settings-landing-first = Den første kanalen dei kan lese

community-settings-system-messages-off = Av

community-settings-auth-tip = Kva AUTH tyder

community-settings-add = Legg til

community-settings-no-relays = Det er ikkje registrert noko relé for dette fellesskapet.

community-settings-iroh-relays = Bruker dei offentlege reléa til iroh, som n0 driv.

community-settings-learn-more = Les meir

community-settings-relays-lede = Alle meldingar, kanalar og medlemslister i dette fellesskapet ligg på desse reléa, ende-til-ende-krypterte.

community-settings-relays-hint = Eit nytt relé blir sjekka og får heile historikken til fellesskapet før nokon flyttar dit, og dei gamle reléa fortel medlemene kvar alle har flytta.

community-settings-relay-auth = Auth

community-settings-voice-relays-lede = Talekanalane går gjennom desse reléa, ende-til-ende-krypterte. Kvart relé ser kvar deltakarane koplar til frå.

community-settings-no-matches = Ingen treff.

community-settings-no-bans = Ingen er utestengde frå dette fellesskapet.

community-settings-select-all = Vel alle ({ $count })

community-settings-deselect-all = Vel bort alle ({ $count })

community-settings-select-matches = Vel treffa ({ $count })

community-settings-deselect-matches = Vel bort treffa ({ $count })

community-settings-bans-lede = Ein utestengd medlem kan ikkje skrive eller snakke nokon stad i dette fellesskapet, og kan ikkje bli med igjen før utestenginga er oppheva.

community-settings-bans-count = { $count } av { $max }

community-settings-unban-all = Opphev alle utestengingane

community-settings-unban = Opphev for { $count }

community-settings-unbanning = Opphevar for { $count }...

community-settings-selected = { $count ->
    [one] { $count } medlem er vald
   *[other] { $count } medlemer er valde
}

community-settings-clear = Vel bort

community-settings-audit-reading = Hentar historikken til fellesskapet…

community-settings-audit-empty = Det har ikkje skjedd noko her enno.

community-settings-show-more = Vis meir

community-settings-audit-compacted = Noko av historikken frå før eit nøkkelbyte denne eininga ikkje var med på, kan ikkje lesast.

community-settings-sync-report = Synkroniseringsrapport

community-settings-refresh = Oppdater

community-settings-audit-lede = Alle endringar i dette fellesskapet, signerte av den som gjorde dei.

community-settings-saving-progress = Lagrar { $percent } %

community-settings-saving = Lagrar...

community-settings-save-before-closing = Lagre eller nullstill endringane før du lukkar

community-settings-unsaved = Du har endringar som ikkje er lagra

community-settings-reset = Nullstill

community-settings-save = Lagre endringane

community-settings-unnamed = Fellesskap

community-settings-report-reading = Hentar kontrollplanet…

community-settings-report-flagged = Verdt å sjå på

community-settings-report-full = Heile rapporten

community-settings-report-lede = Slik les denne eininga fellesskapet. Rapporten har berre versjonar og korte ID-ar, så han er trygg å dele.

community-settings-report-close = Lukk

community-settings-report-copy = Kopier rapporten

community-settings-not-deleted = Ikkje sletta

community-settings-not-deleted-text = Namnet stemde ikkje, så ingenting er endra.

community-settings-delete-failed = Klarte ikkje å slette

community-settings-leave-failed = Klarte ikkje å forlate fellesskapet

community-settings-auth-title = Dette reléet bruker AUTH

community-settings-auth-text = AUTH-relé ber alle appar logge inn med Nostr-nøkkelen sin. Vector loggar inn som deg, så reléet kan knyte npub-en din til dette fellesskapet kvar gong du koplar til. Utan AUTH ser reléet berre dei anonyme Concord-nøklane til fellesskapet. Vil du ha raskare samband og betre personvern, bør du bruke relé utan AUTH.

community-settings-relays-max = Høgst { $max } relé.

community-settings-relays-checking = Sjekkar dei nye reléa

community-settings-relay-refused = Dette reléet kan ikkje vere vert for fellesskapet

community-settings-relay-cant-hold = { $relay } kan ikkje vere vert for dette fellesskapet.

community-settings-move-title = Før fellesskapet flyttar

community-settings-move-text = { $cautions }<br><br>Flytte likevel?

community-settings-move-anyway = Flytt likevel

community-settings-moving = Flyttar til nye relé

community-settings-moved = Alle følgjer med fellesskapet til dei nye reléa

community-settings-moved-gaps = Flytta, men med nokre hol

community-settings-unban-failed = Klarte ikkje å oppheve utestenginga

community-settings-report-copied = Synkroniseringsrapporten er kopiert

community-settings-report-unread = Klarte ikkje å lese rapporten.

community-settings-audit-unread = Klarte ikkje å lese handlingsloggen.

community-settings-caution-throttled = { $relays } bremsa opp då vi sende ein kort serie testhendingar. Eit fellesskap på eit relé med fartsgrense kan miste innlegg og kome i utakt når det er mykje som skjer.

community-settings-caution-tor = { $count ->
    [one] { $relays } kan berre nåast over Tor. Medlemer som bruker Vector over Standard eller I2P, når det ikkje.
   *[other] { $relays } kan berre nåast over Tor. Medlemer som bruker Vector over Standard eller I2P, når dei ikkje.
}

community-settings-caution-tor-last = { $count ->
    [one] { $relays } kan berre nåast over Tor. Medlemer som bruker Vector over Standard eller I2P, når det ikkje, og utan noko anna relé mistar dei fellesskapet.
   *[other] { $relays } kan berre nåast over Tor. Medlemer som bruker Vector over Standard eller I2P, når dei ikkje, og utan noko anna relé mistar dei fellesskapet.
}

community-settings-caution-i2p = { $count ->
    [one] { $relays } kan berre nåast over I2P. Medlemer som bruker Vector over Standard eller Tor, når det ikkje.
   *[other] { $relays } kan berre nåast over I2P. Medlemer som bruker Vector over Standard eller Tor, når dei ikkje.
}

community-settings-caution-i2p-last = { $count ->
    [one] { $relays } kan berre nåast over I2P. Medlemer som bruker Vector over Standard eller Tor, når det ikkje, og utan noko anna relé mistar dei fellesskapet.
   *[other] { $relays } kan berre nåast over I2P. Medlemer som bruker Vector over Standard eller Tor, når dei ikkje, og utan noko anna relé mistar dei fellesskapet.
}

community-art-upload-stopped = Opplastinga stoppa

community-art-icon-failed = Klarte ikkje å oppdatere ikonet

community-art-pick-icon = Vel eit ikon for fellesskapet

community-art-pick-image = Vel eit bilete

community-art-unreadable = Klarte ikkje å lese biletet
