### sv: machine-drafted, awaiting review by native speakers.

roles-section-role-list = Rollista
    .keys = roller roll lista ordning rang skapa behörigheter

roles-section-everyone-permissions = Behörigheter
    .keys = alla roll behörigheter bannlys sparka hantera

roles-section-role-display = Visning
    .keys = roll namn färg åtkomst kanal omfång

roles-section-role-permissions = Behörigheter
    .keys = roll behörigheter bannlys sparka hantera

roles-section-role-members = Medlemmar
    .keys = roll medlemmar innehavare tilldela ge

roles-perm-manage-community = Hantera community
    .desc = Ändra communityns namn, ikon och beskrivning.

roles-perm-manage-channels = Hantera kanaler
    .desc = Skapa, byta namn på och ta bort kanaler.

roles-perm-manage-roles = Hantera roller
    .desc = Skapa och redigera roller under sin egen, och ge dem till medlemmar.

roles-perm-create-invites = Skapa inbjudningar
    .desc = Skapa inbjudningslänkar och bjuda in personer direkt.

roles-perm-view-audit-log = Visa granskningslogg
    .desc = Se loggen över modererings- och hanteringsåtgärder.

roles-perm-kick = Sparka ut medlemmar
    .desc = Ta bort medlemmar under sig. En utsparkad medlem kan gå med igen.

roles-perm-ban = Bannlysa medlemmar
    .desc = Bannlysa medlemmar under sig, tysta dem och stänga ute dem för gott.

roles-perm-manage-messages = Hantera meddelanden
    .desc = Dölja meddelanden från medlemmar under sig.

roles-perm-pin = Fästa meddelanden
    .desc = Fästa meddelanden i en kanal så att alla ser dem.

roles-perm-timeout = Ge medlemmar timeout
    .desc = Tysta medlemmar under sig en stund.

roles-perm-manage-nicknames = Hantera smeknamn
    .desc = Ändra smeknamn för medlemmar under sig.

roles-perm-view-channels = Visa kanaler
    .desc = Se kanaler och läsa det som skrivs i dem.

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

roles-perm-speak = Tala
    .desc = Prata i samtal.

roles-perm-video = Video
    .desc = Dela sin kamera eller skärm i samtal.

roles-perm-priority = Prioriterad talare
    .desc = Bli hörd över andra medan de pratar.

roles-perm-mute = Tysta medlemmar
    .desc = Tysta medlemmar under sig i samtal.

roles-perm-deafen = Stänga av ljud för medlemmar
    .desc = Stänga av ljudet för medlemmar under sig i samtal.

roles-perm-move = Flytta medlemmar
    .desc = Flytta medlemmar under sig mellan samtal.

roles-perm-mention-everyone = Nämna @everyone
    .desc = Avisera alla på en gång och nämna vilken roll som helst.

roles-perm-change-nickname = Ändra smeknamn
    .desc = Välja vad de kallas i den här communityn.

roles-group-community = Community

roles-group-moderation = Moderering

roles-group-channels = Kanaler

roles-group-voice = Röst

roles-group-chat = Chatt

roles-title = Roller

roles-loading = Läser in...

roles-private-channel = en privat kanal

roles-owner = Ägare

roles-none = Inga roller än. Skapa en för att börja ge medlemmar behörigheter.

roles-unnamed = Namnlös roll

roles-held = { $count ->
    [one] { $count } medlem
   *[other] { $count } medlemmar
}

roles-held-everyone = alla medlemmar

roles-upgrade-title = Nya roller finns tillgängliga

roles-upgrade-text = @everyone, kanal- och röstbehörigheter, och roller som du kan ta bort. Alla roller följer med, och privata kanaler behåller vem som kan läsa dem.

roles-upgrade = Byt

roles-create = Skapa roll

roles-lede = Medlemmar får behörigheterna från varje roll de har. En roll kan bara hantera rollerna under sig, så ordningen spelar roll: dra för att ordna.

roles-count = { $max ->
    [one] { $count } av { $max } roll
   *[other] { $count } av { $max } roller
}

roles-back = Alla roller

roles-everyone-lede = Vad varje medlem har innan någon roll. En roll kan lägga till, aldrig ta bort.

roles-custom-colour = Egen färg

roles-preview-unnamed = ny roll

roles-new = Ny roll

roles-read-only = Den här rollen står på din nivå eller högre, så du kan visa den men inte ändra den.

roles-name = Rollnamn

roles-colour = Rollfärg

roles-display-separately = Visa medlemmar separat
    .desc = Lista rollens medlemmar under rollens namn i medlemslistan.

roles-mentionable = Låt vem som helst nämna den här rollen
    .desc = Annars aviserar den bara medlemmar som kan nämna @everyone.

roles-access = Åtkomst

roles-access-every-channel = Alla kanaler

roles-access-only = Endast #{ $channel }

roles-access-hint = En roll som är begränsad till en privat kanal är den kanalens åtkomstlista: att ha den är det som låter någon läsa där. Detta kan inte ändras när rollen väl finns.

roles-access-scoped = Endast #{ $channel }. Att ha den här rollen är det som låter någon läsa den kanalen.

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

roles-delete = Ta bort roll

roles-new-name = ny roll

roles-this-role = den här rollen

roles-delete-title = Ta bort roll

roles-delete-text = { $holders ->
    [0] Ta bort { $name }? Det går inte att ångra.
    [one] Ta bort { $name }? Medlemmen som har den förlorar dess behörigheter. Det går inte att ångra.
   *[other] Ta bort { $name }? De { $holders } medlemmar som har den förlorar dess behörigheter. Det går inte att ångra.
}

roles-switch-title = Byt till de nya rollerna

roles-switch-text = Lägger till @everyone, kanalbehörigheter och borttagning av roller. Alla roller följer med. Medlemmar med en äldre Vector behåller rollerna från före bytet och ser inte senare ändringar förrän de uppdaterar.

roles-switch = Byt

roles-name-required = En roll behöver ett namn

roles-change-failed = Det gick inte att ändra rollerna

roles-holders-failed = Det gick inte att ändra vem som har den här rollen
