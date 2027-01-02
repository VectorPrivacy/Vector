### nb: machine-drafted, awaiting review by native speakers.
roles-section-role-list = Rolleliste
    .keys = roller rolleliste rekkefølge rangering opprett tillatelser
roles-section-everyone-permissions = Tillatelser
    .keys = alle rolle tillatelser utesteng kast ut administrer
roles-section-role-display = Visning
    .keys = rollenavn farge tilgang kanal omfang
roles-section-role-permissions = Tillatelser
    .keys = rolle tillatelser utesteng kast ut administrer
roles-section-role-members = Medlemmer
    .keys = rolle medlemmer innehavere tildel gi

roles-perm-manage-community = Administrer fellesskapet
    .desc = Endre navnet, ikonet og beskrivelsen til fellesskapet.
roles-perm-manage-channels = Administrer kanaler
    .desc = Opprette, slette og gi nytt navn til kanaler.
roles-perm-manage-roles = Administrer roller
    .desc = Opprette og redigere lavere roller, og gi dem til medlemmer.
roles-perm-create-invites = Opprett invitasjoner
    .desc = Lage invitasjonslenker og invitere folk direkte.
roles-perm-view-audit-log = Se revisjonslogg
    .desc = Se hva moderatorer og administratorer har gjort.
roles-perm-kick = Kast ut medlemmer
    .desc = Fjerne medlemmer med lavere rolle. De som kastes ut, kan bli med igjen.
roles-perm-ban = Utesteng medlemmer
    .desc = Stenge ute medlemmer med lavere rolle for godt, så de verken kan lese eller skrive.
roles-perm-manage-messages = Administrer meldinger
    .desc = Skjule meldinger fra medlemmer med lavere rolle.
roles-perm-pin = Fest meldinger
    .desc = Feste meldinger i en kanal så alle kan se dem.
roles-perm-manage-threads = Administrer tråder
    .desc = Låse innlegg og redigere tittel og tagger på alles innlegg.
roles-perm-timeout = Gi medlemmer timeout
    .desc = Gjøre at medlemmer med lavere rolle ikke kan skrive en stund.
roles-perm-manage-nicknames = Administrer kallenavn
    .desc = Endre kallenavnet til medlemmer med lavere rolle.
roles-perm-view-channels = Se kanaler
    .desc = Se kanaler og lese det som skrives der.
roles-perm-view-channels-locks = Når dette er av, blir kanaler private: bare rollene og medlemmene en kanal tillater, kan lese den.
roles-perm-send = Send meldinger
    .desc = Skrive i kanaler.
roles-perm-threads = Send i tråder
    .desc = Svare i tråder.
roles-perm-attach = Legg ved filer
    .desc = Dele bilder, videoer og filer.
roles-perm-react = Legg til reaksjoner
    .desc = Reagere på meldinger.
roles-perm-history = Les meldingshistorikk
    .desc = Lese det som ble skrevet før de fikk tilgang til en kanal.
roles-perm-connect = Koble til
    .desc = Bli med i anrop.
roles-perm-speak = Snakk
    .desc = Snakke i anrop.
roles-perm-video = Video
    .desc = Dele kamera eller skjerm i anrop.
roles-perm-priority = Prioritert taler
    .desc = Høres tydeligere enn andre mens de snakker.
roles-perm-mute = Demp medlemmer
    .desc = Dempe medlemmer med lavere rolle i anrop.
roles-perm-deafen = Slå av lyden for medlemmer
    .desc = Slå av lyden for medlemmer med lavere rolle i anrop.
roles-perm-move = Flytt medlemmer
    .desc = Flytte medlemmer med lavere rolle mellom anrop.
roles-perm-mention-everyone = Nevn @everyone
    .desc = Varsle alle på én gang og nevne alle roller.
roles-perm-change-nickname = Endre kallenavn
    .desc = Velge hva de selv kalles i dette fellesskapet.

roles-group-community = Fellesskap
roles-group-moderation = Moderering
roles-group-channels = Kanaler
roles-group-voice = Tale
roles-group-chat = Chat

roles-title = Roller
roles-loading = Laster …
roles-private-channel = en privat kanal
roles-owner = Eier
roles-none = Ingen roller ennå. Opprett en for å gi medlemmer tillatelser.
roles-unnamed = Rolle uten navn
roles-held = { $count ->
    [one] { $count } medlem
   *[other] { $count } medlemmer
}
roles-held-everyone = alle medlemmer
roles-upgrade-title = Nye roller er tilgjengelige
roles-upgrade-text = @everyone, tillatelser for kanaler og tale, og roller du kan slette. Alle roller blir med over, og de som kan lese private kanaler, er de samme som før.
roles-upgrade = Bytt
roles-create = Opprett rolle
roles-lede = Medlemmer får tillatelsene til alle rollene de har. En rolle kan bare administrere rollene under seg, så rekkefølgen betyr noe: Dra for å endre den.
roles-count = { $max ->
    [one] { $count } av { $max } rolle
   *[other] { $count } av { $max } roller
}

roles-back = Alle roller
roles-everyone-lede = Det alle medlemmer kan, uansett rolle. En rolle kan gi mer, men aldri ta noe bort.
roles-custom-colour = Egendefinert farge
roles-preview-unnamed = ny rolle
roles-new = Ny rolle
roles-read-only = Denne rollen er på samme nivå som din eller høyere, så du kan se den, men ikke endre den.
roles-name = Rollenavn
roles-colour = Rollefarge
roles-display-separately = Vis medlemmene for seg selv
    .desc = Samle medlemmene under navnet på rollen i medlemslisten.
roles-mentionable = La alle nevne denne rollen
    .desc = Ellers er det bare medlemmer som kan nevne @everyone, som varsler rollen.
roles-access = Tilgang
roles-access-every-channel = Alle kanaler
roles-access-only = Bare #{ $channel }
roles-access-hint = En rolle som hører til en privat kanal, bestemmer hvem som har tilgang: Bare de som har rollen, kan lese der. Dette kan ikke endres når rollen er opprettet.
roles-access-scoped = Bare #{ $channel }. De som har denne rollen, kan lese kanalen.
roles-access-everywhere = Alle kanaler.
roles-permissions-lede = Du kan bare slå på tillatelser du selv har.
roles-all-hold = Alle har allerede denne rollen.
roles-no-matches = Ingen treff.
roles-cancel = Avbryt
roles-adding = Legger til …
roles-add = Legg til
roles-add-count = Legg til { $count }
roles-nobody = Ingen har denne rollen ennå.
roles-remove = Fjern fra rollen
roles-members = Medlemmer
roles-add-members = Legg til medlemmer
roles-delete = Slett rolle

roles-new-name = ny rolle
roles-this-role = denne rollen
roles-delete-title = Slett rolle
roles-delete-text = { $holders ->
    [0] Slette { $name }? Dette kan ikke angres.
    [one] Slette { $name }? Medlemmet som har rollen, mister tillatelsene den ga. Dette kan ikke angres.
   *[other] Slette { $name }? De { $holders } medlemmene som har rollen, mister tillatelsene den ga. Dette kan ikke angres.
}
roles-switch-title = Bytt til de nye rollene
roles-switch-text = Legger til @everyone, kanaltillatelser og mulighet til å slette roller. Alle roller blir med over. Medlemmer med en eldre versjon av Vector beholder rollene slik de var før byttet, og ser ikke senere endringer før de oppdaterer.
roles-switch = Bytt
roles-name-required = En rolle må ha et navn
roles-change-failed = Kunne ikke endre rollene
roles-holders-failed = Kunne ikke endre hvem som har denne rollen
