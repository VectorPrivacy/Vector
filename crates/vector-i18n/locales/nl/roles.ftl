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
    .desc = Rollen onder de eigen rol maken, bewerken en aan leden geven.
roles-perm-create-invites = Uitnodigingen maken
    .desc = Uitnodigingslinks maken en mensen rechtstreeks uitnodigen.
roles-perm-view-audit-log = Auditlogboek bekijken
    .desc = Het overzicht van acties van moderators en beheerders bekijken.
roles-perm-kick = Leden uit de community zetten
    .desc = Leden met een lagere rol uit de community zetten. Ze kunnen wel opnieuw lid worden.
roles-perm-ban = Leden bannen
    .desc = Leden met een lagere rol voorgoed buitensluiten. Ze kunnen niets meer zeggen en niet terugkomen.
roles-perm-manage-messages = Berichten beheren
    .desc = Berichten verbergen van leden met een lagere rol.
roles-perm-pin = Berichten vastzetten
    .desc = Berichten vastzetten in een kanaal, zodat iedereen ze ziet.
roles-perm-manage-threads = Threads beheren
    .desc = Posts op slot zetten en van elke post de titel en tags bewerken.
roles-perm-timeout = Leden een time-out geven
    .desc = Leden met een lagere rol tijdelijk het zwijgen opleggen.
roles-perm-manage-nicknames = Bijnamen beheren
    .desc = De bijnaam wijzigen van leden met een lagere rol.
roles-perm-view-channels = Kanalen bekijken
    .desc = Kanalen zien en lezen wat er wordt geplaatst.
roles-perm-view-channels-locks = Zolang dit uit staat, worden kanalen privé: alleen de rollen en leden die een kanaal toestaat, kunnen het lezen.
roles-perm-send = Berichten versturen
    .desc = Berichten plaatsen in kanalen.
roles-perm-threads = Versturen in threads
    .desc = Antwoorden in threads.
roles-perm-attach = Bestanden bijvoegen
    .desc = Afbeeldingen, video's en bestanden delen.
roles-perm-react = Reacties toevoegen
    .desc = Reageren op berichten.
roles-perm-history = Berichtgeschiedenis lezen
    .desc = Lezen wat er is geplaatst voordat iemand toegang tot een kanaal kreeg.
roles-perm-connect = Verbinden
    .desc = Meedoen aan gesprekken.
roles-perm-speak = Spreken
    .desc = Praten in gesprekken.
roles-perm-video = Video
    .desc = De camera of het scherm delen in gesprekken.
roles-perm-priority = Voorrang bij spreken
    .desc = Harder klinken dan anderen tijdens het praten.
roles-perm-mute = Leden dempen
    .desc = Leden met een lagere rol dempen in gesprekken.
roles-perm-deafen = Geluid van leden uitschakelen
    .desc = Het geluid uitschakelen van leden met een lagere rol in gesprekken.
roles-perm-move = Leden verplaatsen
    .desc = Leden met een lagere rol naar een ander gesprek verplaatsen.
roles-perm-mention-everyone = @everyone vermelden
    .desc = Iedereen tegelijk een melding sturen en elke rol vermelden.
roles-perm-change-nickname = Bijnaam wijzigen
    .desc = De eigen naam in deze community kiezen.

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
roles-upgrade-text = @everyone, machtigingen voor kanalen en spraak, en rollen die je kunt verwijderen. Al je rollen blijven bestaan en privékanalen blijven leesbaar voor dezelfde leden.
roles-upgrade = Overschakelen
roles-create = Rol maken
roles-lede = Leden krijgen de machtigingen van al hun rollen. Een rol kan alleen de rollen eronder beheren, dus de volgorde telt. Sleep om die aan te passen.
roles-count = { $max ->
    [one] { $count } van { $max } rol
   *[other] { $count } van { $max } rollen
}

## One role's pages

roles-back = Alle rollen
roles-everyone-lede = Wat elk lid standaard mag, ook zonder rol. Een rol kan er iets aan toevoegen, maar nooit iets van afhalen.
roles-custom-colour = Eigen kleur
roles-preview-unnamed = nieuwe rol
roles-new = Nieuwe rol
roles-read-only = Deze rol staat even hoog als die van jou of hoger. Je kunt hem dus wel bekijken, maar niet wijzigen.
roles-name = Rolnaam
roles-colour = Rolkleur
roles-display-separately = Leden apart tonen
    .desc = De leden staan in de ledenlijst onder de naam van de rol.
roles-mentionable = Iedereen mag deze rol vermelden
    .desc = Als dit uitstaat, krijgt de rol alleen een melding van leden die @everyone mogen vermelden.
roles-access = Toegang
roles-access-every-channel = Alle kanalen
roles-access-only = Alleen #{ $channel }
roles-access-hint = Een rol voor één privékanaal bepaalt wie daar toegang heeft: alleen wie de rol heeft, kan er lezen. Dit kun je na het maken niet meer wijzigen.
roles-access-scoped = Alleen #{ $channel }. Wie deze rol heeft, kan dat kanaal lezen.
roles-access-everywhere = Alle kanalen.
roles-permissions-lede = Je kunt alleen machtigingen aanzetten die je zelf hebt.
roles-all-hold = Iedereen heeft deze rol al.
roles-no-matches = Geen resultaten.
roles-cancel = Annuleren
roles-adding = Toevoegen...
roles-add = Toevoegen
roles-add-count = { $count } toevoegen
roles-nobody = Nog niemand heeft deze rol.
roles-remove = Rol afnemen
roles-members = Leden
roles-add-members = Leden toevoegen
roles-delete = Rol verwijderen

## Deleting a role, and switching a community to the new roles

roles-new-name = nieuwe rol
roles-this-role = deze rol
roles-delete-title = Rol verwijderen
roles-delete-text = { $holders ->
    [0] { $name } verwijderen? Dit kun je niet ongedaan maken.
    [one] { $name } verwijderen? Het lid met deze rol raakt de bijbehorende machtigingen kwijt. Dit kun je niet ongedaan maken.
   *[other] { $name } verwijderen? De { $holders } leden met deze rol raken de bijbehorende machtigingen kwijt. Dit kun je niet ongedaan maken.
}
roles-switch-title = Overstappen op de nieuwe rollen
roles-switch-text = Hiermee krijg je @everyone, kanaalmachtigingen en de mogelijkheid om rollen te verwijderen. Al je rollen blijven bestaan. Leden met een oudere versie van Vector houden de rollen van vóór de overstap en zien latere wijzigingen pas na een update.
roles-switch = Overschakelen
roles-name-required = Geef de rol een naam
roles-change-failed = Rollen wijzigen mislukt
roles-holders-failed = Leden van deze rol wijzigen mislukt
