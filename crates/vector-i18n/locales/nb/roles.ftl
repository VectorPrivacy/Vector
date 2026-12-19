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
    .desc = Endre fellesskapets navn, ikon og beskrivelse.
roles-perm-manage-channels = Administrer kanaler
    .desc = Opprette, gi nytt navn til og slette kanaler.
roles-perm-manage-roles = Administrer roller
    .desc = Opprette og redigere roller under sin egen, og gi dem til medlemmer.
roles-perm-create-invites = Opprett invitasjoner
    .desc = Lage invitasjonslenker og invitere folk direkte.
roles-perm-view-audit-log = Se revisjonslogg
    .desc = Se oversikten over modererings- og administrasjonshandlinger.
roles-perm-kick = Kast ut medlemmer
    .desc = Fjerne medlemmer under seg. Et medlem som er kastet ut kan bli med igjen.
roles-perm-ban = Utesteng medlemmer
    .desc = Utestenge medlemmer under seg, slik at de blir stilnet og kuttet av for godt.
roles-perm-manage-messages = Administrer meldinger
    .desc = Skjule meldinger fra medlemmer under seg.
roles-perm-pin = Fest meldinger
    .desc = Feste meldinger i en kanal så alle kan se dem.
roles-perm-timeout = Gi medlemmer tidsavbrudd
    .desc = Stilne medlemmer under seg en stund.
roles-perm-manage-nicknames = Administrer kallenavn
    .desc = Endre kallenavnene til medlemmer under seg.
roles-perm-view-channels = Se kanaler
    .desc = Se kanaler og lese det som postes i dem.
roles-perm-send = Send meldinger
    .desc = Poste i kanaler.
roles-perm-threads = Send i tråder
    .desc = Svare i tråder.
roles-perm-attach = Legg ved filer
    .desc = Dele bilder, videoer og filer.
roles-perm-react = Legg til reaksjoner
    .desc = Reagere på meldinger.
roles-perm-history = Les meldingshistorikk
    .desc = Lese det som ble postet før de kunne se en kanal.
roles-perm-connect = Koble til
    .desc = Bli med i anrop.
roles-perm-speak = Snakke
    .desc = Snakke i anrop.
roles-perm-video = Video
    .desc = Dele kameraet eller skjermen sin i anrop.
roles-perm-priority = Prioritert taler
    .desc = Bli hørt over andre mens de snakker.
roles-perm-mute = Demp medlemmer
    .desc = Dempe medlemmer under seg i anrop.
roles-perm-deafen = Slå av innkommende lyd for medlemmer
    .desc = Slå av innkommende lyd for medlemmer under seg i anrop.
roles-perm-move = Flytt medlemmer
    .desc = Flytte medlemmer under seg mellom anrop.
roles-perm-mention-everyone = Nevn @everyone
    .desc = Varsle alle på én gang, og nevne enhver rolle.
roles-perm-change-nickname = Endre kallenavn
    .desc = Velge hva de kalles i dette fellesskapet.

roles-group-community = Fellesskap
roles-group-moderation = Moderering
roles-group-channels = Kanaler
roles-group-voice = Tale
roles-group-chat = Chat

roles-title = Roller
roles-loading = Laster …
roles-private-channel = en privat kanal
roles-owner = Eier
roles-none = Ingen roller ennå. Opprett en for å begynne å gi medlemmer tillatelser.
roles-unnamed = Rolle uten navn
roles-held = { $count ->
    [one] { $count } medlem
   *[other] { $count } medlemmer
}
roles-held-everyone = alle medlemmer
roles-upgrade-title = Nye roller er tilgjengelige
roles-upgrade-text = @everyone, tillatelser for kanaler og tale, og roller du kan slette. Alle roller blir med over, og private kanaler beholder hvem som kan lese dem.
roles-upgrade = Bytt
roles-create = Opprett rolle
roles-lede = Medlemmer får tillatelsene til hver rolle de har. En rolle kan bare administrere rollene under seg, så rekkefølgen betyr noe: dra for å ordne.
roles-count = { $max ->
    [one] { $count } av { $max } rolle
   *[other] { $count } av { $max } roller
}

roles-back = Alle roller
roles-everyone-lede = Det alle medlemmer har før noen rolle. En rolle kan legge til, aldri ta bort.
roles-custom-colour = Egendefinert farge
roles-preview-unnamed = ny rolle
roles-new = Ny rolle
roles-read-only = Denne rollen står på eller over din egen, så du kan se den, men ikke endre den.
roles-name = Rollenavn
roles-colour = Rollefarge
roles-display-separately = Vis medlemmer separat
    .desc = List medlemmene under rollens navn i medlemslisten.
roles-mentionable = La alle nevne denne rollen
    .desc = Ellers varsler bare medlemmer som kan nevne @everyone den.
roles-access = Tilgang
roles-access-every-channel = Alle kanaler
roles-access-only = Bare #{ $channel }
roles-access-hint = En rolle knyttet til en privat kanal er kanalens tilgangsliste: å ha den er det som lar noen lese der. Dette kan ikke endres når rollen først finnes.
roles-access-scoped = Bare #{ $channel }. Å ha denne rollen er det som lar noen lese den kanalen.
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
    [one] Slette { $name }? Medlemmet som har den mister tillatelsene den ga. Dette kan ikke angres.
   *[other] Slette { $name }? De { $holders } medlemmene som har den mister tillatelsene den ga. Dette kan ikke angres.
}
roles-switch-title = Bytt til de nye rollene
roles-switch-text = Legger til @everyone, kanaltillatelser og sletting av roller. Alle roller blir med over. Medlemmer på en eldre Vector beholder rollene fra før byttet og ser ikke senere endringer før de oppdaterer.
roles-switch = Bytt
roles-name-required = En rolle trenger et navn
roles-change-failed = Rollene kunne ikke endres
roles-holders-failed = Kunne ikke endre hvem som har denne rollen
