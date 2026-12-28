### sv: machine-drafted, awaiting review by native speakers.

roles-section-role-list = Rollista
    .keys = roller roll lista ordning rang skapa behörigheter

roles-section-everyone-permissions = Behörigheter
    .keys = alla everyone roll behörigheter bannlysa sparka hantera

roles-section-role-display = Visning
    .keys = roll namn färg åtkomst kanal

roles-section-role-permissions = Behörigheter
    .keys = roll behörigheter bannlysa sparka hantera

roles-section-role-members = Medlemmar
    .keys = roll medlemmar tilldela ge

roles-perm-manage-community = Hantera communityn
    .desc = Ändra communityns namn, ikon och beskrivning.

roles-perm-manage-channels = Hantera kanaler
    .desc = Skapa, byta namn på och radera kanaler.

roles-perm-manage-roles = Hantera roller
    .desc = Skapa och redigera roller under sin egen och ge dem till medlemmar.

roles-perm-create-invites = Skapa inbjudningar
    .desc = Skapa inbjudningslänkar och bjuda in folk direkt.

roles-perm-view-audit-log = Visa granskningslogg
    .desc = Se vem som har modererat och ändrat något i communityn.

roles-perm-kick = Sparka ut medlemmar
    .desc = Ta bort medlemmar under sig. Den som sparkas ut kan gå med igen.

roles-perm-ban = Bannlysa medlemmar
    .desc = Bannlysa medlemmar under sig, så att de tystas och stängs ute för gott.

roles-perm-manage-messages = Hantera meddelanden
    .desc = Dölja meddelanden från medlemmar under sig.

roles-perm-pin = Fästa meddelanden
    .desc = Fästa meddelanden i en kanal så att alla ser dem.
roles-perm-manage-threads = Hantera trådar
    .desc = Låsa inlägg och redigera rubriker och taggar på alla inlägg.

roles-perm-timeout = Ge medlemmar timeout
    .desc = Tysta medlemmar under sig en stund.

roles-perm-manage-nicknames = Hantera smeknamn
    .desc = Byta smeknamn på medlemmar under sig.

roles-perm-view-channels = Visa kanaler
    .desc = Se kanaler och läsa det som skrivs i dem.
roles-perm-view-channels-locks = När det är av blir kanaler privata: bara de roller och medlemmar som en kanal tillåter kan läsa den.

roles-perm-send = Skicka meddelanden
    .desc = Skriva i kanaler.

roles-perm-threads = Skriva i trådar
    .desc = Svara i trådar.

roles-perm-attach = Bifoga filer
    .desc = Dela bilder, videor och filer.

roles-perm-react = Lägga till reaktioner
    .desc = Reagera på meddelanden.

roles-perm-history = Läsa meddelandehistorik
    .desc = Läsa det som skrevs innan de kunde se en kanal.

roles-perm-connect = Ansluta
    .desc = Gå med i samtal.

roles-perm-speak = Prata
    .desc = Prata i samtal.

roles-perm-video = Video
    .desc = Dela sin kamera eller skärm i samtal.

roles-perm-priority = Prioriterad talare
    .desc = Höras över andra när de pratar.

roles-perm-mute = Stänga av medlemmars mikrofon
    .desc = Stänga av mikrofonen för medlemmar under sig i samtal.

roles-perm-deafen = Stänga av ljudet för medlemmar
    .desc = Stänga av ljudet för medlemmar under sig i samtal.

roles-perm-move = Flytta medlemmar
    .desc = Flytta medlemmar under sig mellan samtal.

roles-perm-mention-everyone = Nämna @everyone
    .desc = Avisera alla på en gång och nämna vilken roll som helst.

roles-perm-change-nickname = Byta smeknamn
    .desc = Välja vad de kallas i communityn.

roles-group-community = Community

roles-group-moderation = Moderering

roles-group-channels = Kanaler

roles-group-voice = Röst

roles-group-chat = Chatt

roles-title = Roller

roles-loading = Laddar...

roles-private-channel = en privat kanal

roles-owner = Ägare

roles-none = Inga roller än. Skapa en för att börja ge medlemmar behörigheter.

roles-unnamed = Namnlös roll

roles-held = { $count ->
    [one] { $count } medlem
   *[other] { $count } medlemmar
}

roles-held-everyone = alla medlemmar

roles-upgrade-title = Det finns nya roller

roles-upgrade-text = @everyone, kanal- och röstbehörigheter och roller som går att radera. Alla roller följer med, och samma personer kan läsa de privata kanalerna.

roles-upgrade = Byt

roles-create = Skapa roll

roles-lede = Medlemmar får behörigheterna från alla roller de har. En roll kan bara hantera roller under sig, så ordningen spelar roll: dra för att ändra den.

roles-count = { $max ->
    [one] { $count } av { $max } roll
   *[other] { $count } av { $max } roller
}

roles-back = Alla roller

roles-everyone-lede = Det alla medlemmar har utan någon roll. En roll kan lägga till, men aldrig ta bort.

roles-custom-colour = Egen färg

roles-preview-unnamed = ny roll

roles-new = Ny roll

roles-read-only = Rollen ligger på din nivå eller högre, så du kan se den men inte ändra den.

roles-name = Rollens namn

roles-colour = Rollens färg

roles-display-separately = Visa medlemmarna för sig
    .desc = Visar medlemmarna under rollens namn i medlemslistan.

roles-mentionable = Låt alla nämna rollen
    .desc = Annars kan bara medlemmar som får nämna @everyone avisera den.

roles-access = Åtkomst

roles-access-every-channel = Alla kanaler

roles-access-only = Bara #{ $channel }

roles-access-hint = En roll för en privat kanal styr vilka som kan läsa där: bara de som har rollen. Det går inte att ändra när rollen har skapats.

roles-access-scoped = Bara #{ $channel }. De som har rollen kan läsa kanalen.

roles-access-everywhere = Alla kanaler.

roles-permissions-lede = Du kan bara slå på behörigheter som du själv har.

roles-all-hold = Alla har redan den här rollen.

roles-no-matches = Inga träffar.

roles-cancel = Avbryt

roles-adding = Lägger till...

roles-add = Lägg till

roles-add-count = Lägg till { $count }

roles-nobody = Ingen har den här rollen än.

roles-remove = Ta bort från rollen

roles-members = Medlemmar

roles-add-members = Lägg till medlemmar

roles-delete = Radera rollen

roles-new-name = ny roll

roles-this-role = den här rollen

roles-delete-title = Radera rollen

roles-delete-text = { $holders ->
    [0] Radera { $name }? Det går inte att ångra.
    [one] Radera { $name }? Medlemmen som har rollen förlorar behörigheterna. Det går inte att ångra.
   *[other] Radera { $name }? De { $holders } medlemmar som har rollen förlorar behörigheterna. Det går inte att ångra.
}

roles-switch-title = Byt till de nya rollerna

roles-switch-text = Ger dig @everyone, kanalbehörigheter och roller som går att radera. Alla roller följer med. Medlemmar med en äldre Vector behåller rollerna från före bytet och ser inga ändringar förrän de uppdaterar.

roles-switch = Byt

roles-name-required = En roll behöver ett namn

roles-change-failed = Det gick inte att ändra rollerna

roles-holders-failed = Det gick inte att ändra vem som har den här rollen
