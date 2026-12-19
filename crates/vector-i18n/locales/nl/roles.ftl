### nl: machine-drafted, awaiting review by native speakers.

## Sections

roles-section-role-list = Rollenlijst
    .keys = rollen rollenlijst volgorde rang maken machtigingen permissions roles
roles-section-everyone-permissions = Machtigingen
    .keys = iedereen rol machtigingen rechten ban verwijderen beheren permissions kick manage
roles-section-role-display = Weergave
    .keys = rol naam kleur toegang kanaal bereik colour color access channel scope
roles-section-role-permissions = Machtigingen
    .keys = rol machtigingen rechten ban verwijderen beheren permissions kick manage
roles-section-role-members = Leden
    .keys = rol leden houders toewijzen geven members assign give

## Permissions a role can hold

roles-perm-manage-community = Community beheren
    .desc = De naam, het pictogram en de beschrijving van de community wijzigen.
roles-perm-manage-channels = Kanalen beheren
    .desc = Kanalen maken, hernoemen en verwijderen.
roles-perm-manage-roles = Rollen beheren
    .desc = Rollen onder de eigen rol maken en bewerken en aan leden geven.
roles-perm-create-invites = Uitnodigingen maken
    .desc = Uitnodigingslinks maken en mensen rechtstreeks uitnodigen.
roles-perm-view-audit-log = Auditlogboek bekijken
    .desc = Het overzicht van moderatie- en beheeracties zien.
roles-perm-kick = Leden uit de community zetten
    .desc = Leden onder de eigen rol verwijderen. Een verwijderd lid kan opnieuw toetreden.
roles-perm-ban = Leden bannen
    .desc = Leden onder de eigen rol bannen, ze het zwijgen opleggen en voorgoed buitensluiten.
roles-perm-manage-messages = Berichten beheren
    .desc = Berichten van leden onder de eigen rol verbergen.
roles-perm-pin = Berichten vastzetten
    .desc = Berichten vastzetten in een kanaal zodat iedereen ze ziet.
roles-perm-timeout = Leden een time-out geven
    .desc = Leden onder de eigen rol een tijdje het zwijgen opleggen.
roles-perm-manage-nicknames = Bijnamen beheren
    .desc = De bijnamen van leden onder de eigen rol wijzigen.
roles-perm-view-channels = Kanalen bekijken
    .desc = Kanalen zien en lezen wat erin wordt geplaatst.
roles-perm-send = Berichten versturen
    .desc = Berichten plaatsen in kanalen.
roles-perm-threads = Versturen in draden
    .desc = Reageren in draden.
roles-perm-attach = Bestanden bijvoegen
    .desc = Afbeeldingen, video's en bestanden delen.
roles-perm-react = Reacties toevoegen
    .desc = Reageren op berichten.
roles-perm-history = Berichtgeschiedenis lezen
    .desc = Lezen wat is geplaatst voordat ze een kanaal konden zien.
roles-perm-connect = Verbinden
    .desc = Deelnemen aan gesprekken.
roles-perm-speak = Spreken
    .desc = Praten in gesprekken.
roles-perm-video = Video
    .desc = Hun camera of scherm delen in gesprekken.
roles-perm-priority = Voorrangsspreker
    .desc = Gehoord worden boven anderen terwijl ze praten.
roles-perm-mute = Leden dempen
    .desc = Leden onder de eigen rol dempen in gesprekken.
roles-perm-deafen = Geluid van leden uitschakelen
    .desc = Het geluid van leden onder de eigen rol uitschakelen in gesprekken.
roles-perm-move = Leden verplaatsen
    .desc = Leden onder de eigen rol tussen gesprekken verplaatsen.
roles-perm-mention-everyone = @everyone vermelden
    .desc = Iedereen tegelijk een melding sturen en elke rol vermelden.
roles-perm-change-nickname = Bijnaam wijzigen
    .desc = Kiezen onder welke naam ze in deze community bekend zijn.

## The groups the permissions are listed under

roles-group-community = Community
roles-group-moderation = Moderatie
roles-group-channels = Kanalen
roles-group-voice = Spraak
roles-group-chat = Chat

## The role list

roles-title = Rollen
roles-loading = Laden...
roles-private-channel = een privékanaal
roles-owner = Eigenaar
roles-none = Nog geen rollen. Maak er een om leden machtigingen te geven.
roles-unnamed = Naamloze rol
roles-held = { $count ->
    [one] { $count } lid
   *[other] { $count } leden
}
roles-held-everyone = alle leden
roles-upgrade-title = Nieuwe rollen beschikbaar
roles-upgrade-text = @everyone, kanaal- en spraakmachtigingen en rollen die je kunt verwijderen. Elke rol blijft behouden en privékanalen houden bij wie ze kan lezen.
roles-upgrade = Overschakelen
roles-create = Rol maken
roles-lede = Leden krijgen de machtigingen van elke rol die ze hebben. Een rol kan alleen de rollen eronder beheren, dus de volgorde telt: sleep om te ordenen.
roles-count = { $max ->
    [one] { $count } van { $max } rol
   *[other] { $count } van { $max } rollen
}

## One role's pages

roles-back = Alle rollen
roles-everyone-lede = Wat elk lid heeft vóór enige rol. Een rol kan er iets aan toevoegen, nooit iets van afnemen.
roles-custom-colour = Eigen kleur
roles-preview-unnamed = nieuwe rol
roles-new = Nieuwe rol
roles-read-only = Deze rol staat gelijk aan of boven je eigen rol, dus je kunt hem bekijken maar niet wijzigen.
roles-name = Rolnaam
roles-colour = Rolkleur
roles-display-separately = Leden apart tonen
    .desc = Toon de leden onder de naam van de rol in de ledenlijst.
roles-mentionable = Iedereen mag deze rol vermelden
    .desc = Anders sturen alleen leden die @everyone mogen vermelden een melding.
roles-access = Toegang
roles-access-every-channel = Elk kanaal
roles-access-only = Alleen #{ $channel }
roles-access-hint = Een rol voor één privékanaal is de toegangslijst van dat kanaal: wie hem heeft, kan daar lezen. Dit kan niet meer worden gewijzigd als de rol eenmaal bestaat.
roles-access-scoped = Alleen #{ $channel }. Wie deze rol heeft, kan dat kanaal lezen.
roles-access-everywhere = Elk kanaal.
roles-permissions-lede = Je kunt alleen machtigingen aanzetten die je zelf hebt.
roles-all-hold = Iedereen heeft deze rol al.
roles-no-matches = Geen resultaten.
roles-cancel = Annuleren
roles-adding = Toevoegen...
roles-add = Toevoegen
roles-add-count = { $count } toevoegen
roles-nobody = Nog niemand heeft deze rol.
roles-remove = Uit rol verwijderen
roles-members = Leden
roles-add-members = Leden toevoegen
roles-delete = Rol verwijderen

## Deleting a role, and switching a community to the new roles

roles-new-name = nieuwe rol
roles-this-role = deze rol
roles-delete-title = Rol verwijderen
roles-delete-text = { $holders ->
    [0] { $name } verwijderen? Dit kan niet ongedaan worden gemaakt.
    [one] { $name } verwijderen? Het lid dat deze rol heeft, verliest de machtigingen ervan. Dit kan niet ongedaan worden gemaakt.
   *[other] { $name } verwijderen? De { $holders } leden die deze rol hebben, verliezen de machtigingen ervan. Dit kan niet ongedaan worden gemaakt.
}
roles-switch-title = Overschakelen naar de nieuwe rollen
roles-switch-text = Voegt @everyone, kanaalmachtigingen en het verwijderen van rollen toe. Elke rol blijft behouden. Leden met een oudere Vector houden de rollen van vóór de overstap en zien latere wijzigingen pas na een update.
roles-switch = Overschakelen
roles-name-required = Een rol heeft een naam nodig
roles-change-failed = De rollen konden niet worden gewijzigd
roles-holders-failed = Kon niet wijzigen wie deze rol heeft
