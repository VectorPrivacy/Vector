### af: machine-drafted, awaiting review by native speakers.

roles-section-role-list = Rollys
    .keys = rolle rol lys volgorde rang skep toestemmings

roles-section-everyone-permissions = Toestemmings
    .keys = almal everyone rol toestemmings verban skop uit bestuur

roles-section-role-display = Vertoon
    .keys = rol naam kleur toegang kanaal omvang

roles-section-role-permissions = Toestemmings
    .keys = rol toestemmings verban skop uit bestuur

roles-section-role-members = Lede
    .keys = rol lede houers toeken gee

roles-perm-manage-community = Bestuur gemeenskap
    .desc = Verander die gemeenskap se naam, ikoon en beskrywing.

roles-perm-manage-channels = Bestuur kanale
    .desc = Skep, hernoem en vee kanale uit.

roles-perm-manage-roles = Bestuur rolle
    .desc = Skep en wysig rolle onder hul eie, en gee dit vir lede.

roles-perm-create-invites = Skep uitnodigings
    .desc = Maak uitnodigingskakels en nooi mense direk.

roles-perm-view-audit-log = Bekyk ouditlog
    .desc = Sien die rekord van moderering en bestuur.

roles-perm-kick = Skop lede uit
    .desc = Verwyder lede onder hulle. Iemand wat uitgeskop is, kan weer aansluit.

roles-perm-ban = Verban lede
    .desc = Verban lede onder hulle, wat hulle stilmaak en vir goed afsny.

roles-perm-manage-messages = Bestuur boodskappe
    .desc = Versteek boodskappe van lede onder hulle.

roles-perm-pin = Pen boodskappe vas
    .desc = Pen boodskappe in ’n kanaal vas sodat almal dit kan sien.

roles-perm-manage-threads = Bestuur drade
    .desc = Sluit plasings, en wysig enige plasing se titel en etikette.

roles-perm-timeout = Skors lede tydelik
    .desc = Maak lede onder hulle vir ’n ruk stil.

roles-perm-manage-nicknames = Bestuur byname
    .desc = Verander die byname van lede onder hulle.

roles-perm-view-channels = Bekyk kanale
    .desc = Sien kanale en lees wat daarin geplaas word.
roles-perm-view-channels-locks = Terwyl dit af is, word kanale privaat: net die rolle en lede wat ’n kanaal toelaat, kan dit lees.

roles-perm-send = Stuur boodskappe
    .desc = Plaas in kanale.

roles-perm-threads = Stuur in drade
    .desc = Antwoord in drade.

roles-perm-attach = Heg lêers aan
    .desc = Deel prente, video’s en lêers.

roles-perm-react = Voeg reaksies by
    .desc = Reageer op boodskappe.

roles-perm-history = Lees boodskapgeskiedenis
    .desc = Lees wat geplaas is voordat hulle ’n kanaal kon sien.

roles-perm-connect = Koppel
    .desc = Sluit by oproepe aan.

roles-perm-speak = Praat
    .desc = Praat in oproepe.

roles-perm-video = Video
    .desc = Deel hul kamera of skerm in oproepe.

roles-perm-priority = Voorkeurspreker
    .desc = Word bo ander gehoor terwyl hulle praat.

roles-perm-mute = Demp lede
    .desc = Demp lede onder hulle in oproepe.

roles-perm-deafen = Maak lede doof
    .desc = Skakel klank af vir lede onder hulle in oproepe.

roles-perm-move = Skuif lede
    .desc = Skuif lede onder hulle tussen oproepe.

roles-perm-mention-everyone = Vermeld @everyone
    .desc = Stel almal gelyk in kennis, en vermeld enige rol.

roles-perm-change-nickname = Verander bynaam
    .desc = Kies hoe hulle in hierdie gemeenskap bekend is.

roles-group-community = Gemeenskap

roles-group-moderation = Moderering

roles-group-channels = Kanale

roles-group-voice = Stem

roles-group-chat = Klets

roles-title = Rolle

roles-loading = Laai...

roles-private-channel = ’n privaat kanaal

roles-owner = Eienaar

roles-none = Nog geen rolle nie. Skep een om toestemmings vir lede te begin gee.

roles-unnamed = Naamlose rol

roles-held = { $count ->
    [one] { $count } lid
   *[other] { $count } lede
}

roles-held-everyone = alle lede

roles-upgrade-title = Nuwe rolle is beskikbaar

roles-upgrade-text = @everyone, toestemmings vir kanale en stem, en rolle wat jy kan uitvee. Elke rol word oorgedra, en wie privaat kanale kan lees, bly dieselfde.

roles-upgrade = Skakel oor

roles-create = Skep rol

roles-lede = Lede kry die toestemmings van elke rol wat hulle het. ’n Rol kan net die rolle onder hom bestuur, so die volgorde maak saak: sleep om te rangskik.

roles-count = { $max ->
    [one] { $count } van { $max } rol
   *[other] { $count } van { $max } rolle
}

roles-back = Alle rolle

roles-everyone-lede = Wat elke lid het voor enige rol. ’n Rol kan daarby voeg, maar nooit daarvan wegneem nie.

roles-custom-colour = Eie kleur

roles-preview-unnamed = nuwe rol

roles-new = Nuwe rol

roles-read-only = Hierdie rol is op dieselfde vlak as joune of hoër, so jy kan dit bekyk maar nie verander nie.

roles-name = Rol se naam

roles-colour = Rol se kleur

roles-display-separately = Wys lede apart
    .desc = Lys die rol se lede onder sy naam in die ledelys.

roles-mentionable = Laat enigiemand hierdie rol vermeld
    .desc = Anders kan net lede wat @everyone kan vermeld, dit in kennis stel.

roles-access = Toegang

roles-access-every-channel = Elke kanaal

roles-access-only = Net #{ $channel }

roles-access-hint = ’n Rol wat tot ’n privaat kanaal beperk is, is daardie kanaal se toegangslys: wie die rol het, kan daar lees. Dit kan nie verander word nadat die rol geskep is nie.

roles-access-scoped = Net #{ $channel }. Wie hierdie rol het, kan daardie kanaal lees.

roles-access-everywhere = Elke kanaal.

roles-permissions-lede = Jy kan net toestemmings aanskakel wat jy self het.

roles-all-hold = Almal het reeds hierdie rol.

roles-no-matches = Niks gevind nie.

roles-cancel = Kanselleer

roles-adding = Voeg by...

roles-add = Voeg by

roles-add-count = Voeg { $count } by

roles-nobody = Niemand het nog hierdie rol nie.

roles-remove = Verwyder uit rol

roles-members = Lede

roles-add-members = Voeg lede by

roles-delete = Vee rol uit

roles-new-name = nuwe rol

roles-this-role = hierdie rol

roles-delete-title = Vee rol uit

roles-delete-text = { $holders ->
    [0] Vee { $name } uit? Dit kan nie ongedaan gemaak word nie.
    [one] Vee { $name } uit? Die lid wat dit het, verloor die toestemmings daarvan. Dit kan nie ongedaan gemaak word nie.
   *[other] Vee { $name } uit? Die { $holders } lede wat dit het, verloor die toestemmings daarvan. Dit kan nie ongedaan gemaak word nie.
}

roles-switch-title = Skakel oor na die nuwe rolle

roles-switch-text = Voeg @everyone, kanaaltoestemmings en die uitvee van rolle by. Elke rol word oorgedra. Lede met ’n ouer Vector behou die rolle van voor die oorskakeling en sien nie latere veranderinge totdat hulle bywerk nie.

roles-switch = Skakel oor

roles-name-required = ’n Rol het ’n naam nodig

roles-change-failed = Die rolle kon nie verander word nie

roles-holders-failed = Kon nie verander wie hierdie rol het nie
