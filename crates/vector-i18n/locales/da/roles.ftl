### da: machine-drafted, awaiting review by native speakers.
roles-section-role-list = Rolleliste
    .keys = roller rolle liste rækkefølge rang opret tilladelser
roles-section-everyone-permissions = Tilladelser
    .keys = alle everyone rolle tilladelser bandlys smid ud administrere
roles-section-role-display = Visning
    .keys = rolle navn farve adgang kanal område
roles-section-role-permissions = Tilladelser
    .keys = rolle tilladelser bandlys smid ud administrere
roles-section-role-members = Medlemmer
    .keys = rolle medlemmer hvem tildel giv

roles-perm-manage-community = Administrér fællesskab
    .desc = Skifte fællesskabets navn, ikon og beskrivelse.
roles-perm-manage-channels = Administrér kanaler
    .desc = Oprette, omdøbe og slette kanaler.
roles-perm-manage-roles = Administrér roller
    .desc = Oprette og redigere roller under deres egen og give dem til medlemmer.
roles-perm-create-invites = Opret invitationer
    .desc = Lave invitationslinks og invitere folk direkte.
roles-perm-view-audit-log = Se aktivitetslog
    .desc = Se, hvad moderatorer og administratorer har foretaget sig.
roles-perm-kick = Smid medlemmer ud
    .desc = Fjerne medlemmer under dem. Et medlem, der er smidt ud, kan komme med igen.
roles-perm-ban = Bandlys medlemmer
    .desc = Bandlyse medlemmer under dem, så de ikke kan skrive og er lukket ude for altid.
roles-perm-manage-messages = Administrér beskeder
    .desc = Skjule beskeder fra medlemmer under dem.
roles-perm-pin = Fastgør beskeder
    .desc = Fastgøre beskeder i en kanal, så alle kan se dem.
roles-perm-manage-threads = Administrér tråde
    .desc = Låse opslag og redigere titel og tags på alles opslag.
roles-perm-timeout = Sæt medlemmer i timeout
    .desc = Forhindre medlemmer under dem i at skrive i et stykke tid.
roles-perm-manage-nicknames = Administrér kaldenavne
    .desc = Skifte kaldenavne for medlemmer under dem.
roles-perm-view-channels = Se kanaler
    .desc = Se kanaler og læse, hvad der skrives i dem.
roles-perm-view-channels-locks = Når det er slået fra, bliver kanaler private: kun de roller og medlemmer, en kanal tillader, kan læse den.
roles-perm-send = Send beskeder
    .desc = Skrive i kanaler.
roles-perm-threads = Send i tråde
    .desc = Svare i tråde.
roles-perm-attach = Vedhæft filer
    .desc = Dele billeder, videoer og filer.
roles-perm-react = Tilføj reaktioner
    .desc = Reagere på beskeder.
roles-perm-history = Læs beskedhistorik
    .desc = Læse, hvad der blev skrevet, før de kunne se en kanal.
roles-perm-connect = Opret forbindelse
    .desc = Deltage i opkald.
roles-perm-speak = Tal
    .desc = Tale i opkald.
roles-perm-video = Video
    .desc = Dele deres kamera eller skærm i opkald.
roles-perm-priority = Prioriteret taler
    .desc = Blive hørt over andre, mens de taler.
roles-perm-mute = Slå medlemmers mikrofon fra
    .desc = Slå mikrofonen fra for medlemmer under dem i opkald.
roles-perm-deafen = Slå medlemmers lyd fra
    .desc = Slå lyden fra for medlemmer under dem i opkald.
roles-perm-move = Flyt medlemmer
    .desc = Flytte medlemmer under dem mellem opkald.
roles-perm-mention-everyone = Nævn @everyone
    .desc = Give alle besked på én gang og nævne alle roller.
roles-perm-change-nickname = Skift kaldenavn
    .desc = Vælge, hvad de hedder i dette fællesskab.

roles-group-community = Fællesskab
roles-group-moderation = Moderation
roles-group-channels = Kanaler
roles-group-voice = Tale
roles-group-chat = Chat

roles-title = Roller
roles-loading = Indlæser...
roles-private-channel = en privat kanal
roles-owner = Ejer
roles-none = Ingen roller endnu. Opret en for at give medlemmer flere tilladelser.
roles-unnamed = Rolle uden navn
roles-held = { $count ->
    [one] { $count } medlem
   *[other] { $count } medlemmer
}
roles-held-everyone = alle medlemmer
roles-upgrade-title = Nye roller er tilgængelige
roles-upgrade-text = @everyone, tilladelser til kanaler og tale og roller, du kan slette. Alle roller følger med, og de samme personer kan stadig læse de private kanaler.
roles-upgrade = Skift
roles-create = Opret rolle
roles-lede = Medlemmer får tilladelserne fra alle de roller, de har. En rolle kan kun administrere roller under sig selv, så rækkefølgen betyder noget. Træk for at flytte dem.
roles-count = { $max ->
    [one] { $count } af { $max } rolle
   *[other] { $count } af { $max } roller
}

roles-back = Alle roller
roles-everyone-lede = Det, alle medlemmer kan, før de får en rolle. En rolle kan give flere tilladelser, men aldrig tage nogen fra dem.
roles-custom-colour = Egen farve
roles-preview-unnamed = ny rolle
roles-new = Ny rolle
roles-read-only = Rollen er på samme niveau som din egen eller højere, så du kan se den, men ikke ændre den.
roles-name = Rollenavn
roles-colour = Rollefarve
roles-display-separately = Vis medlemmer separat
    .desc = Vis medlemmerne under rollens navn på medlemslisten.
roles-mentionable = Lad alle nævne denne rolle
    .desc = Ellers kan kun medlemmer, der må nævne @everyone, give den besked.
roles-access = Adgang
roles-access-every-channel = Alle kanaler
roles-access-only = Kun #{ $channel }
roles-access-hint = En rolle til en privat kanal er kanalens adgangsliste: Den, der har rollen, kan læse med. Det kan ikke ændres, når rollen er oprettet.
roles-access-scoped = Kun #{ $channel }. Den, der har rollen, kan læse med i kanalen.
roles-access-everywhere = Alle kanaler.
roles-permissions-lede = Du kan kun slå tilladelser til, som du selv har.
roles-all-hold = Alle har allerede rollen.
roles-no-matches = Ingen resultater.
roles-cancel = Annullér
roles-adding = Tilføjer...
roles-add = Tilføj
roles-add-count = Tilføj { $count }
roles-nobody = Ingen har rollen endnu.
roles-remove = Fjern fra rolle
roles-members = Medlemmer
roles-add-members = Tilføj medlemmer
roles-delete = Slet rolle

roles-new-name = ny rolle
roles-this-role = denne rolle
roles-delete-title = Slet rolle
roles-delete-text = { $holders ->
    [0] Vil du slette rollen { $name }? Det kan ikke fortrydes.
    [one] Vil du slette rollen { $name }? Medlemmet, der har den, mister dens tilladelser. Det kan ikke fortrydes.
   *[other] Vil du slette rollen { $name }? De { $holders } medlemmer, der har den, mister dens tilladelser. Det kan ikke fortrydes.
}
roles-switch-title = Skift til de nye roller
roles-switch-text = Tilføjer @everyone, kanaltilladelser og sletning af roller. Alle roller følger med. Medlemmer på en ældre Vector beholder rollerne fra før skiftet og ser ikke senere ændringer, før de opdaterer.
roles-switch = Skift
roles-name-required = En rolle skal have et navn
roles-change-failed = Rollerne kunne ikke ændres
roles-holders-failed = Kunne ikke ændre, hvem der har rollen
