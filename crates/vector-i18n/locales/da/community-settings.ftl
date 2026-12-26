### da: machine-drafted, awaiting review by native speakers.
community-settings-page-overview = Oversigt
community-settings-page-relays = Relays
community-settings-page-roles = Roller
community-settings-page-bans = Bandlysninger
community-settings-page-audit = Aktivitetslog

community-settings-section-identity = Ikon og navn
    .keys = ikon avatar logo billede navn titel omdøb
community-settings-section-banner = Banner
    .keys = banner omslag header grafik baggrund billede
community-settings-section-description = Beskrivelse
    .keys = beskrivelse om bio resumé
community-settings-section-system-messages = Systembeskeder
    .keys = systembeskeder velkomst farvel kom med forlod medlem kanal
community-settings-section-landing-channel = Startkanal
    .keys = startkanal første start nye medlemmer regler velkomst bekræft captcha introduktion
community-settings-section-relay-list = Relays for fællesskabet
    .keys = relays servere hosting netværk nostr
community-settings-section-voice-relays = Talerelays
    .keys = tale relays iroh opkald lyd
community-settings-section-ban-list = Bandlyste medlemmer
    .keys = bandlysning bandlyst ophæv blokeret fjernet
community-settings-section-audit-list = Aktivitetslog
    .keys = aktivitetslog historik ændringer handlinger hvem hvornår optegnelse

community-settings-relay-invalid = Det er ikke en relay-adresse.
community-settings-relay-scheme = Brug wss://, eller ws:// til en .onion- eller .i2p-adresse.
community-settings-relay-listed = Det relay er allerede på listen.
community-settings-voice-relay-scheme = Et talerelay er en https://-adresse.
community-settings-voice-relays-max = { $count ->
    [one] Højst { $count } talerelay.
   *[other] Højst { $count } talerelays.
}

community-settings-new = Nyt
community-settings-add-banner = Tilføj et banner
community-settings-no-banner = Intet banner
community-settings-change-icon = Skift ikon
community-settings-change-banner = Skift banner
community-settings-remove = Fjern
community-settings-remove-banner = Fjern banner
community-settings-name = Navn på fællesskabet
community-settings-icon-hint = Ikonet vises i fællesskabslinjen og ved siden af alle invitationer. Kvadratiske billeder passer bedst.
community-settings-description-hint = Hvad dette fællesskab handler om
community-settings-system-messages = Velkomst- og farvelbeskeder
community-settings-system-messages-hint = I en privat kanal kan kun de medlemmer, der har adgang til kanalen, se dem.
community-settings-landing = Her starter nye medlemmer
community-settings-landing-hint = Den åbnes først, når de er kommet med, indtil de vælger en anden kanal.
community-settings-landing-first = Den første kanal, de kan læse
community-settings-system-messages-off = Fra

community-settings-auth-tip = Hvad AUTH betyder
community-settings-add = Tilføj
community-settings-no-relays = Der er ingen relays registreret for fællesskabet.
community-settings-iroh-relays = Bruger irohs offentlige relays, der drives af n0.
community-settings-learn-more = Læs mere
community-settings-relays-lede = Alle beskeder, kanaler og medlemslister i fællesskabet ligger på disse relays, ende-til-ende-krypteret.
community-settings-relays-hint = Et nyt relay bliver tjekket og får fællesskabets hele historik, før nogen flytter til det, og de gamle relays fortæller medlemmerne, hvor fællesskabet er flyttet hen.
community-settings-relay-auth = Auth
community-settings-voice-relays-lede = Talekanaler forbindes via disse relays, ende-til-ende-krypteret. Hvert relay kan se, hvor deltagerne forbinder fra.

community-settings-no-matches = Ingen resultater.
community-settings-no-bans = Ingen er bandlyst fra dette fællesskab.
community-settings-select-all = Vælg alle ({ $count })
community-settings-deselect-all = Fravælg alle ({ $count })
community-settings-select-matches = Vælg resultater ({ $count })
community-settings-deselect-matches = Fravælg resultater ({ $count })
community-settings-bans-lede = Et bandlyst medlem kan ikke skrive nogen steder i fællesskabet og kan ikke komme med igen, før bandlysningen er ophævet.
community-settings-bans-count = { $count } af { $max }
community-settings-unban-all = Ophæv alle
community-settings-unban = Ophæv { $count }
community-settings-unbanning = Ophæver { $count }...
community-settings-selected = { $count ->
    [one] { $count } medlem valgt
   *[other] { $count } medlemmer valgt
}
community-settings-clear = Ryd

community-settings-audit-reading = Læser fællesskabets historik…
community-settings-audit-empty = Der er ikke sket noget her endnu.
community-settings-show-more = Vis mere
community-settings-audit-compacted = Noget af historikken fra før en nøglefornyelse, som denne enhed ikke var med til, kan ikke læses.
community-settings-sync-report = Synkroniseringsrapport
community-settings-refresh = Opdatér
community-settings-audit-lede = Alle ændringer i fællesskabet, signeret af den, der lavede dem.

community-settings-saving-progress = Gemmer { $percent } %
community-settings-saving = Gemmer...
community-settings-save-before-closing = Gem eller nulstil dine ændringer, før du lukker
community-settings-unsaved = Du har ugemte ændringer
community-settings-reset = Nulstil
community-settings-save = Gem ændringer

community-settings-unnamed = Fællesskab

community-settings-report-reading = Læser styringsdata…
community-settings-report-flagged = Værd at se på
community-settings-report-full = Fuld rapport
community-settings-report-lede = Sådan ser fællesskabet ud på denne enhed. Rapporten indeholder kun versioner og korte ID'er og er sikker at dele.
community-settings-report-close = Luk
community-settings-report-copy = Kopiér rapport

community-settings-not-deleted = Ikke slettet
community-settings-not-deleted-text = Navnet passede ikke, så intet blev ændret.
community-settings-delete-failed = Kunne ikke slette
community-settings-leave-failed = Kunne ikke forlade fællesskabet

community-settings-auth-title = Dette relay bruger AUTH
community-settings-auth-text = AUTH-relays beder alle apps om at logge ind med en Nostr-nøgle. Vector logger ind som dig, så relayet kan knytte din npub til dette fællesskab, hver gang du opretter forbindelse. Uden AUTH ser relayet kun fællesskabet gennem Concords anonyme nøgler.

    Brug relays uden AUTH for hurtigere forbindelser og mere privatliv.
community-settings-relays-max = Højst { $max } relays.
community-settings-relays-checking = Tjekker de nye relays
community-settings-relay-refused = Relayet kan ikke bruges til fællesskabet
community-settings-relay-cant-hold = { $relay } kan ikke rumme fællesskabet.
community-settings-move-title = Før fællesskabet flytter
community-settings-move-text = { $cautions }<br><br>Vil du flytte alligevel?
community-settings-move-anyway = Flyt alligevel
community-settings-moving = Flytter til nye relays
community-settings-moved = Alle følger med fællesskabet til de nye relays
community-settings-moved-gaps = Flyttet, men med et par huller
community-settings-unban-failed = Kunne ikke ophæve bandlysningen
community-settings-report-copied = Synkroniseringsrapport kopieret
community-settings-report-unread = Rapporten kunne ikke læses.
community-settings-audit-unread = Aktivitetsloggen kunne ikke læses.

community-settings-caution-throttled = { $relays } bremsede en kort byge af testhændelser. Et fællesskab på et relay med hastighedsgrænse kan miste beskeder og komme ud af takt, når der er travlt.
community-settings-caution-tor = { $count ->
    [one] { $relays } kan kun nås via Tor. Medlemmer, der bruger Vector via Standard eller I2P, kan ikke nå det.
   *[other] { $relays } kan kun nås via Tor. Medlemmer, der bruger Vector via Standard eller I2P, kan ikke nå dem.
}
community-settings-caution-tor-last = { $count ->
    [one] { $relays } kan kun nås via Tor. Medlemmer, der bruger Vector via Standard eller I2P, kan ikke nå det, og uden andre relays tilbage mister de dette fællesskab.
   *[other] { $relays } kan kun nås via Tor. Medlemmer, der bruger Vector via Standard eller I2P, kan ikke nå dem, og uden andre relays tilbage mister de dette fællesskab.
}
community-settings-caution-i2p = { $count ->
    [one] { $relays } kan kun nås via I2P. Medlemmer, der bruger Vector via Standard eller Tor, kan ikke nå det.
   *[other] { $relays } kan kun nås via I2P. Medlemmer, der bruger Vector via Standard eller Tor, kan ikke nå dem.
}
community-settings-caution-i2p-last = { $count ->
    [one] { $relays } kan kun nås via I2P. Medlemmer, der bruger Vector via Standard eller Tor, kan ikke nå det, og uden andre relays tilbage mister de dette fællesskab.
   *[other] { $relays } kan kun nås via I2P. Medlemmer, der bruger Vector via Standard eller Tor, kan ikke nå dem, og uden andre relays tilbage mister de dette fællesskab.
}

community-art-upload-stopped = Uploaden stoppede
community-art-icon-failed = Kunne ikke opdatere ikonet
community-art-pick-icon = Vælg ikon til fællesskabet
community-art-pick-image = Vælg billede
community-art-unreadable = Billedet kunne ikke læses
