### nb: machine-drafted, awaiting review by native speakers.
community-settings-page-overview = Oversikt
community-settings-page-relays = Reléer
community-settings-page-roles = Roller
community-settings-page-bans = Utestengelser
community-settings-page-audit = Revisjonslogg

community-settings-section-identity = Ikon og navn
    .keys = ikon avatar logo bilde navn tittel gi nytt navn
community-settings-section-banner = Banner
    .keys = banner omslag topptekst bilde bakgrunn
community-settings-section-description = Beskrivelse
    .keys = beskrivelse om bio sammendrag
community-settings-section-system-messages = Systemmeldinger
    .keys = systemmeldinger bli med forlate ble med forlot velkomst kanal
community-settings-section-landing-channel = Startkanal
    .keys = startkanal første start nye medlemmer regler velkomst velkommen verifisering captcha
community-settings-section-relay-list = Vertsreléer
    .keys = reléer servere vert nettverk nostr
community-settings-section-voice-relays = Talereléer
    .keys = talereléer tale iroh anrop lyd
community-settings-section-ban-list = Utestengte medlemmer
    .keys = utestengelser utestengt oppheve blokkert fjernet
community-settings-section-audit-list = Revisjonslogg
    .keys = revisjon logg historikk endringer handlinger hvem når oversikt

community-settings-relay-invalid = Det er ikke en relé-adresse.
community-settings-relay-scheme = Bruk wss://, eller ws:// for en .onion- eller .i2p-adresse.
community-settings-relay-listed = Det reléet står allerede i listen.
community-settings-voice-relay-scheme = Et talerelé er en https://-adresse.
community-settings-voice-relays-max = { $count ->
    [one] Maks { $count } talerelé.
   *[other] Maks { $count } talereléer.
}

community-settings-new = Ny
community-settings-add-banner = Legg til et banner
community-settings-no-banner = Uten banner
community-settings-change-icon = Endre ikon
community-settings-change-banner = Endre banner
community-settings-remove = Fjern
community-settings-remove-banner = Fjern banner
community-settings-name = Navn på fellesskapet
community-settings-icon-hint = Ikonet vises i sidefeltet og ved siden av hver invitasjon. Kvadratiske bilder beskjæres best.
community-settings-description-hint = Hva dette fellesskapet handler om
community-settings-system-messages = Meldinger om hvem som kommer og går
community-settings-system-messages-hint = I en privat kanal er det bare medlemmer med tilgang til kanalen som ser dem.
community-settings-landing = Hvor nye medlemmer starter
community-settings-landing-hint = Nye medlemmer lander her når de blir med, til de velger en annen kanal.
community-settings-landing-first = Første kanal de har tilgang til
community-settings-system-messages-off = Av

community-settings-auth-tip = Hva AUTH betyr
community-settings-add = Legg til
community-settings-no-relays = Ingen reléer er registrert for dette fellesskapet.
community-settings-iroh-relays = Bruker de offentlige reléene til iroh, drevet av n0.
community-settings-learn-more = Les mer
community-settings-relays-lede = Alle meldinger, kanaler og medlemslister i dette fellesskapet ligger på disse reléene, ende-til-ende-kryptert.
community-settings-relays-hint = Et nytt relé blir sjekket og får hele historikken til fellesskapet før noen flytter dit, og de gamle reléene forteller medlemmene hvor alle har flyttet.
community-settings-relay-auth = Auth
community-settings-voice-relays-lede = Talekanaler går gjennom disse reléene, ende-til-ende-kryptert. Hvert relé ser hvor deltakerne kobler til fra.

community-settings-no-matches = Ingen treff.
community-settings-no-bans = Ingen er utestengt fra dette fellesskapet.
community-settings-select-all = Velg alle ({ $count })
community-settings-deselect-all = Fjern alle valg ({ $count })
community-settings-select-matches = Velg treff ({ $count })
community-settings-deselect-matches = Fjern valg av treff ({ $count })
community-settings-bans-lede = Et utestengt medlem kan ikke skrive noe i fellesskapet eller bli med igjen før utestengelsen er opphevet.
community-settings-bans-count = { $count } av { $max }
community-settings-unban-all = Opphev alle
community-settings-unban = Opphev for { $count }
community-settings-unbanning = Opphever for { $count } …
community-settings-selected = { $count ->
    [one] { $count } medlem valgt
   *[other] { $count } medlemmer valgt
}
community-settings-clear = Fjern

community-settings-audit-reading = Leser historikken til dette fellesskapet …
community-settings-audit-empty = Ingenting har skjedd her ennå.
community-settings-show-more = Vis mer
community-settings-audit-compacted = Noe historikk fra før et nøkkelbytte kan ikke leses, fordi denne enheten ikke var med da.
community-settings-sync-report = Synkroniseringsrapport
community-settings-refresh = Oppdater
community-settings-audit-lede = Alle endringer i dette fellesskapet, signert av den som gjorde dem.

community-settings-saving-progress = Lagrer { $percent } %
community-settings-saving = Lagrer …
community-settings-save-before-closing = Lagre eller tilbakestill endringene dine før du lukker
community-settings-unsaved = Du har ulagrede endringer
community-settings-reset = Tilbakestill
community-settings-save = Lagre endringer

community-settings-unnamed = Fellesskap

community-settings-report-reading = Leser kontrolldataene …
community-settings-report-flagged = Verdt å se på
community-settings-report-full = Full rapport
community-settings-report-lede = Hvordan denne enheten leser fellesskapet. Bare versjoner og korte ID-er, så den er trygg å dele.
community-settings-report-close = Lukk
community-settings-report-copy = Kopier rapport

community-settings-not-deleted = Ikke slettet
community-settings-not-deleted-text = Navnet stemte ikke, så ingenting ble endret.
community-settings-delete-failed = Kunne ikke slette
community-settings-leave-failed = Kunne ikke forlate

community-settings-auth-title = Dette reléet bruker AUTH
community-settings-auth-text = AUTH-reléer ber alle apper logge inn med Nostr-nøkkelen sin. Vector logger inn som deg, så reléet kan knytte npub-en din til dette fellesskapet hver gang du kobler til. Uten AUTH ser reléet bare fellesskapet gjennom de anonyme nøklene i Concord.

    For raskere tilkoblinger og bedre personvern, bruk reléer uten AUTH.
community-settings-relays-max = Maks { $max } reléer.
community-settings-relays-checking = Sjekker de nye reléene
community-settings-relay-refused = Dette reléet kan ikke huse fellesskapet
community-settings-relay-cant-hold = { $relay } kan ikke huse dette fellesskapet.
community-settings-move-title = Før fellesskapet flytter
community-settings-move-text = { $cautions }<br><br>Vil du flytte likevel?
community-settings-move-anyway = Flytt likevel
community-settings-moving = Flytter til nye reléer
community-settings-moved = Alle følger med fellesskapet til de nye reléene
community-settings-moved-gaps = Flyttet, med noen hull
community-settings-unban-failed = Kunne ikke oppheve utestengelsen
community-settings-report-copied = Synkroniseringsrapport kopiert
community-settings-report-unread = Kunne ikke lese rapporten.
community-settings-audit-unread = Kunne ikke lese revisjonsloggen.

community-settings-caution-throttled = { $relays } bremset da vi sendte noen testhendelser raskt etter hverandre. På et relé som begrenser trafikken, kan et fellesskap miste innlegg og komme ut av synk når det er travelt.
community-settings-caution-tor = { $count ->
    [one] { $relays } kan bare nås via Tor. Medlemmer som bruker Vector via Standard eller I2P, kommer ikke inn på det.
   *[other] { $relays } kan bare nås via Tor. Medlemmer som bruker Vector via Standard eller I2P, kommer ikke inn på dem.
}
community-settings-caution-tor-last = { $count ->
    [one] { $relays } kan bare nås via Tor. Medlemmer som bruker Vector via Standard eller I2P, kommer ikke inn på det, og uten andre reléer mister de dette fellesskapet.
   *[other] { $relays } kan bare nås via Tor. Medlemmer som bruker Vector via Standard eller I2P, kommer ikke inn på dem, og uten andre reléer mister de dette fellesskapet.
}
community-settings-caution-i2p = { $count ->
    [one] { $relays } kan bare nås via I2P. Medlemmer som bruker Vector via Standard eller Tor, kommer ikke inn på det.
   *[other] { $relays } kan bare nås via I2P. Medlemmer som bruker Vector via Standard eller Tor, kommer ikke inn på dem.
}
community-settings-caution-i2p-last = { $count ->
    [one] { $relays } kan bare nås via I2P. Medlemmer som bruker Vector via Standard eller Tor, kommer ikke inn på det, og uten andre reléer mister de dette fellesskapet.
   *[other] { $relays } kan bare nås via I2P. Medlemmer som bruker Vector via Standard eller Tor, kommer ikke inn på dem, og uten andre reléer mister de dette fellesskapet.
}

community-art-upload-stopped = Opplastingen stoppet
community-art-icon-failed = Kunne ikke oppdatere ikonet
community-art-pick-icon = Velg fellesskapsikon
community-art-pick-image = Velg bilde
community-art-unreadable = Kunne ikke lese bildet
