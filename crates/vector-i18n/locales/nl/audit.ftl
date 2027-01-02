### nl: machine-drafted, awaiting review by native speakers.

### A community's Audit Log: each entry as a sentence, the details it opens to, and the filter.

## The filter

audit-family-all = Alle acties
audit-family-community = Community
audit-family-roles = Rollen
audit-family-members = Leden
audit-family-channels = Kanalen
audit-family-messages = Berichten
audit-family-voice = Spraak

## Names standing in for what can't be named

audit-someone = Iemand
audit-deleted-role = een verwijderde rol
audit-private-channel = een privékanaal
audit-unknown-category = een categorie
audit-permission-unknown = Machtiging { $bit }

## Sentences. $actor is who did it.

audit-community-create = { $actor } heeft de community gemaakt
audit-community-update = { $actor } heeft de community bijgewerkt
audit-roles-activate = { $actor } heeft de community overgezet op de nieuwe rollen
audit-everyone-update = { $actor } heeft gewijzigd wat { $role } kan doen
audit-role-create = { $actor } heeft de rol { $role } gemaakt
audit-role-update = { $actor } heeft de rol { $role } bijgewerkt
audit-role-delete = { $actor } heeft de rol { $role } verwijderd
audit-member-role-give = { $actor } heeft { $member } de rol { $role } gegeven
audit-member-role-take = { $actor } heeft de rol { $role } van { $member } afgenomen
audit-member-roles-update = { $actor } heeft de rollen van { $member } gewijzigd
audit-member-ban = { $actor } heeft { $member } gebannen
audit-member-unban = { $actor } heeft de ban van { $member } opgeheven
audit-banlist-update = { $actor } heeft de banlijst bijgewerkt
audit-member-kick = { $actor } heeft { $member } uit de community gezet
audit-member-timeout = { $actor } heeft { $member } een time-out gegeven
audit-member-timeout-until = { $actor } heeft { $member } een time-out gegeven tot { $until }
audit-member-timeout-remove = { $actor } heeft de time-out van { $member } opgeheven
audit-nick-set-own = { $actor } heeft de eigen bijnaam gewijzigd in { $nick }
audit-nick-set = { $actor } heeft de bijnaam van { $member } gewijzigd in { $nick }
audit-nick-remove-own = { $actor } heeft de eigen bijnaam verwijderd
audit-nick-remove = { $actor } heeft de bijnaam van { $member } verwijderd
audit-channel-create = { $actor } heeft het kanaal { $channel } gemaakt
audit-channel-create-private = { $actor } heeft het privékanaal { $channel } gemaakt
audit-channel-create-voice = { $actor } heeft het spraakkanaal { $channel } gemaakt
audit-channel-create-private-voice = { $actor } heeft het privéspraakkanaal { $channel } gemaakt
audit-channel-update = { $actor } heeft { $channel } bijgewerkt
audit-channel-delete = { $actor } heeft het kanaal { $channel } verwijderd
audit-category-create = { $actor } heeft de categorie { $category } gemaakt
audit-category-update = { $actor } heeft de categorie { $category } bijgewerkt
audit-category-delete = { $actor } heeft de categorie { $category } verwijderd
audit-overwrite-create = { $actor } heeft machtigingen voor { $target } ingesteld in { $channel }
audit-overwrite-update = { $actor } heeft de machtigingen voor { $target } gewijzigd in { $channel }
audit-overwrite-delete = { $actor } heeft de machtigingen voor { $target } gewist in { $channel }
audit-channel-sync = { $actor } heeft { $channel } gesynchroniseerd met { $category }
audit-channel-unsync = { $actor } heeft { $channel } losgekoppeld van de categorie
audit-message-pin = { $actor } heeft een bericht van { $author } vastgezet in { $channel }
audit-message-unpin = { $actor } heeft een bericht van { $author } losgemaakt in { $channel }
audit-pins-update = { $actor } heeft de vastgezette berichten in { $channel } gewijzigd
audit-message-delete = { $actor } heeft een bericht van { $author } verwijderd in { $channel }
audit-invite-create = { $count ->
    [one] { $actor } heeft een uitnodigingslink gemaakt
   *[other] { $actor } heeft { $count } uitnodigingslinks gemaakt
}
audit-invite-delete = { $count ->
    [one] { $actor } heeft een uitnodigingslink ingetrokken
   *[other] { $actor } heeft { $count } uitnodigingslinks ingetrokken
}
audit-keys-lockdown = { $actor } heeft de community vergrendeld en de sleutels vernieuwd
audit-keys-rotate = { $actor } heeft de sleutels van de community vernieuwd
audit-voice-mute = { $actor } heeft { $member } gedempt in { $channel }
audit-voice-unmute = { $actor } heeft het dempen van { $member } opgeheven in { $channel }
audit-voice-deafen = { $actor } heeft het geluid van { $member } uitgeschakeld in { $channel }
audit-voice-undeafen = { $actor } heeft het geluid van { $member } weer ingeschakeld in { $channel }
audit-voice-move = { $actor } heeft { $member } verplaatst naar { $channel }
audit-voice-disconnect = { $actor } heeft { $member } uit { $channel } gehaald
audit-unknown = { $actor } heeft een wijziging aangebracht

## Details, one line each

audit-view-chat = Tekst
audit-view-voice = Spraak
audit-view-forum = Forum
audit-colour-none = geen
audit-detail-rename = Naam: { $old } → { $new }
audit-detail-name = Naam: { $new }
audit-detail-description = Beschrijving gewijzigd
audit-detail-description-removed = Beschrijving verwijderd
audit-detail-topic = Onderwerp: { $topic }
audit-detail-topic-removed = Onderwerp verwijderd
audit-detail-icon-added = Pictogram toegevoegd
audit-detail-icon-removed = Pictogram verwijderd
audit-detail-icon-changed = Pictogram gewijzigd
audit-detail-banner-added = Banner toegevoegd
audit-detail-banner-removed = Banner verwijderd
audit-detail-banner-changed = Banner gewijzigd
audit-detail-landing = Nieuwe leden beginnen in { $channel }
audit-detail-landing-default = Nieuwe leden beginnen in het standaardkanaal
audit-detail-system-off = Berichten over komen en gaan uitgezet
audit-detail-system = Berichten over komen en gaan staan voortaan in { $channel }
audit-detail-system-default = Berichten over komen en gaan staan voortaan in het standaardkanaal
audit-detail-relay-added = Relay { $relay } toegevoegd
audit-detail-relay-removed = Relay { $relay } verwijderd
audit-detail-voice-relay-added = Spraakrelay { $relay } toegevoegd
audit-detail-voice-relay-removed = Spraakrelay { $relay } verwijderd
audit-detail-recolour = Kleur: { $old } → { $new }
audit-detail-colour = Kleur: { $new }
audit-detail-permissions = Machtigingen: { $list }
audit-detail-granted = Verleend: { $list }
audit-detail-revoked = Ingetrokken: { $list }
audit-detail-allowed = Toegestaan: { $list }
audit-detail-unallowed = Niet meer toegestaan: { $list }
audit-detail-denied = Geweigerd: { $list }
audit-detail-undenied = Niet meer geweigerd: { $list }
audit-detail-position = Verplaatst in de lijst
audit-detail-display = Apart getoond in de ledenlijst
audit-detail-display-off = Niet meer apart getoond in de ledenlijst
audit-detail-mentionable = Iedereen kan deze rol vermelden
audit-detail-mentionable-off = Niet meer door iedereen te vermelden
audit-detail-view = Type: { $old } → { $new }
audit-detail-private = Privé gemaakt
audit-detail-moved = Verplaatst naar { $category }
audit-detail-uncategorised = Uit de categorie gehaald
audit-detail-role-added = { $role } toegevoegd
audit-detail-role-removed = { $role } verwijderd
audit-detail-no-roles = Heeft geen rollen
audit-detail-roles = Heeft { $roles }
audit-detail-renick = Bijnaam: { $old } → { $new }
audit-detail-nick-removed = Was { $old }
audit-detail-no-bans = Niemand is gebannen
audit-detail-bans = Gebannen: { $members }
audit-detail-partial = De geschiedenis van hiervoor is samengevoegd toen de sleutels van de community werden vernieuwd. Wat er precies is veranderd, is niet meer bekend.

## When an entry happened

audit-just-now = Zojuist
audit-minutes-ago = { $count ->
    [one] Een minuut geleden
   *[other] { $count } minuten geleden
}
audit-today-at = Vandaag om { $time }
audit-yesterday-at = Gisteren om { $time }
