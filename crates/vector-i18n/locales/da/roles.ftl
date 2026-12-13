roles-section-role-list = Rolleliste
    .keys = roller rolle liste rækkefølge rang opret tilladelser
roles-section-everyone-permissions = Tilladelser
    .keys = alle rolle tilladelser bandlys smid ud administrer
roles-section-role-display = Visning
    .keys = rolle navn farve adgang kanal område
roles-section-role-permissions = Tilladelser
    .keys = rolle tilladelser bandlys smid ud administrer
roles-section-role-members = Medlemmer
    .keys = rolle medlemmer indehavere tildel giv

roles-perm-manage-community = Administrér fællesskab
    .desc = Skift fællesskabets navn, ikon og beskrivelse.
roles-perm-manage-channels = Administrér kanaler
    .desc = Opret, omdøb og slet kanaler.
roles-perm-manage-roles = Administrér roller
    .desc = Opret og redigér roller under deres egen, og giv dem til medlemmer.
roles-perm-create-invites = Opret invitationer
    .desc = Lav invitationslinks og inviter folk direkte.
roles-perm-view-audit-log = Se aktivitetslog
    .desc = Se oversigten over moderations- og administrationshandlinger.
roles-perm-kick = Smid medlemmer ud
    .desc = Fjern medlemmer under dem. Et medlem, der er smidt ud, kan komme tilbage.
roles-perm-ban = Bandlys medlemmer
    .desc = Bandlys medlemmer under dem, så de gøres tavse og lukkes ude for altid.
roles-perm-manage-messages = Administrér beskeder
    .desc = Skjul beskeder fra medlemmer under dem.
roles-perm-pin = Fastgør beskeder
    .desc = Fastgør beskeder i en kanal, så alle kan se dem.
roles-perm-timeout = Sæt medlemmer i timeout
    .desc = Gør medlemmer under dem tavse i et stykke tid.
roles-perm-manage-nicknames = Administrér kaldenavne
    .desc = Skift kaldenavne for medlemmer under dem.
roles-perm-view-channels = Se kanaler
    .desc = Se kanaler og læse, hvad der skrives i dem.
roles-perm-send = Send beskeder
    .desc = Skriv i kanaler.
roles-perm-threads = Send i tråde
    .desc = Svar i tråde.
roles-perm-attach = Vedhæft filer
    .desc = Del billeder, videoer og filer.
roles-perm-react = Tilføj reaktioner
    .desc = Reagér på beskeder.
roles-perm-history = Læs beskedhistorik
    .desc = Læs, hvad der blev skrevet, før de kunne se en kanal.
roles-perm-connect = Opret forbindelse
    .desc = Deltag i opkald.
roles-perm-speak = Tal
    .desc = Tal i opkald.
roles-perm-video = Video
    .desc = Del deres kamera eller skærm i opkald.
roles-perm-priority = Prioriteret taler
    .desc = Blive hørt over andre, mens de taler.
roles-perm-mute = Gør medlemmer lydløse
    .desc = Gør medlemmer under dem lydløse i opkald.
roles-perm-deafen = Gør medlemmer døve
    .desc = Gør medlemmer under dem døve i opkald.
roles-perm-move = Flyt medlemmer
    .desc = Flyt medlemmer under dem mellem opkald.
roles-perm-mention-everyone = Nævn @everyone
    .desc = Giv alle besked på én gang, og nævn enhver rolle.
roles-perm-change-nickname = Skift kaldenavn
    .desc = Vælg, hvad de kaldes i dette fællesskab.

roles-group-community = Fællesskab
roles-group-moderation = Moderation
roles-group-channels = Kanaler
roles-group-voice = Tale
roles-group-chat = Chat

roles-title = Roller
roles-loading = Indlæser...
roles-private-channel = en privat kanal
roles-owner = Ejer
roles-none = Ingen roller endnu. Opret en for at give medlemmer tilladelser.
roles-unnamed = Unavngivet rolle
roles-held = { $count ->
    [one] { $count } medlem
   *[other] { $count } medlemmer
}
roles-held-everyone = alle medlemmer
roles-upgrade-title = Nye roller er tilgængelige
roles-upgrade-text = @everyone, kanal- og taletilladelser og roller, du kan slette. Alle roller bliver med, og private kanaler beholder, hvem der kan læse dem.
roles-upgrade = Skift
roles-create = Opret rolle
roles-lede = Medlemmer får tilladelserne fra alle de roller, de har. En rolle kan kun administrere roller under sig selv, så rækkefølgen har betydning: træk for at arrangere.
roles-count = { $max ->
    [one] { $count } af { $max } rolle
   *[other] { $count } af { $max } roller
}

roles-back = Alle roller
roles-everyone-lede = Det, alle medlemmer har, før nogen rolle kommer til. En rolle kan tilføje til det, men aldrig tage fra det.
roles-custom-colour = Brugerdefineret farve
roles-preview-unnamed = ny rolle
roles-new = Ny rolle
roles-read-only = Denne rolle er på eller over din egen, så du kan se den, men ikke ændre den.
roles-name = Rollenavn
roles-colour = Rollefarve
roles-display-separately = Vis medlemmer separat
    .desc = Vis rollens medlemmer under rollens navn i medlemslisten.
roles-mentionable = Lad alle nævne denne rolle
    .desc = Ellers giver det kun besked til medlemmer, der kan nævne @everyone.
roles-access = Adgang
roles-access-every-channel = Alle kanaler
roles-access-only = Kun #{ $channel }
roles-access-hint = En rolle, der er begrænset til en privat kanal, er den kanals adgangsliste: at have den er det, der giver nogen lov til at læse der. Det kan ikke ændres, når rollen først er oprettet.
roles-access-scoped = Kun #{ $channel }. At have denne rolle er det, der giver nogen lov til at læse den kanal.
roles-access-everywhere = Alle kanaler.
roles-permissions-lede = Du kan kun slå tilladelser til, som du selv har.
roles-all-hold = Alle har allerede denne rolle.
roles-no-matches = Ingen resultater.
roles-cancel = Annullér
roles-adding = Tilføjer...
roles-add = Tilføj
roles-add-count = Tilføj { $count }
roles-nobody = Ingen har denne rolle endnu.
roles-remove = Fjern fra rolle
roles-members = Medlemmer
roles-add-members = Tilføj medlemmer
roles-delete = Slet rolle

roles-new-name = ny rolle
roles-this-role = denne rolle
roles-delete-title = Slet rolle
roles-delete-text = { $holders ->
    [0] Slet { $name }? Det kan ikke fortrydes.
    [one] Slet { $name }? Medlemmet, der har den, mister dens tilladelser. Det kan ikke fortrydes.
   *[other] Slet { $name }? De { $holders } medlemmer, der har den, mister dens tilladelser. Det kan ikke fortrydes.
}
roles-switch-title = Skift til de nye roller
roles-switch-text = Tilføjer @everyone, kanaltilladelser og sletning af roller. Alle roller bliver med. Medlemmer på en ældre Vector beholder rollerne fra før skiftet og ser ikke senere ændringer, før de opdaterer.
roles-switch = Skift
roles-name-required = En rolle skal have et navn
roles-change-failed = Rollerne kunne ikke ændres
roles-holders-failed = Kunne ikke ændre, hvem der har denne rolle
