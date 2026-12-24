### El Registre d’auditoria d’una comunitat: cada entrada com a frase, els detalls que obre i el filtre.
### Els noms d’una frase ($actor, $member, $role, $channel i similars) es mostren en negreta.

## El filtre

audit-family-all = Totes les accions
audit-family-community = Comunitat
audit-family-roles = Rols
audit-family-members = Membres
audit-family-channels = Canals
audit-family-messages = Missatges
audit-family-voice = Veu

## Noms que fan de substitut quan no es pot nomenar

audit-someone = Algú
audit-deleted-role = un rol eliminat
audit-private-channel = un canal privat
audit-unknown-category = una categoria
audit-permission-unknown = Permís { $bit }

## Frases. $actor és qui ho ha fet.

audit-community-create = { $actor } ha creat la comunitat
audit-community-update = { $actor } ha actualitzat la comunitat
audit-roles-activate = { $actor } ha passat la comunitat als seus nous rols
audit-everyone-update = { $actor } ha canviat què pot fer { $role }
audit-role-create = { $actor } ha creat el rol { $role }
audit-role-update = { $actor } ha actualitzat el rol { $role }
audit-role-delete = { $actor } ha eliminat el rol { $role }
audit-member-role-give = { $actor } ha donat a { $member } el rol { $role }
audit-member-role-take = { $actor } ha tret el rol { $role } a { $member }
audit-member-roles-update = { $actor } ha canviat els rols de { $member }
audit-member-ban = { $actor } ha vetat { $member }
audit-member-unban = { $actor } ha aixecat el veto a { $member }
audit-banlist-update = { $actor } ha actualitzat la llista de vetos
audit-member-kick = { $actor } ha expulsat { $member }
audit-member-timeout = { $actor } ha aïllat temporalment { $member }
audit-member-timeout-until = { $actor } ha aïllat temporalment { $member } fins a { $until }
audit-member-timeout-remove = { $actor } ha aixecat l’aïllament temporal de { $member }
audit-nick-set-own = { $actor } ha posat el sobrenom { $nick }
audit-nick-set = { $actor } ha posat a { $member } el sobrenom { $nick }
audit-nick-remove-own = { $actor } ha tret el seu sobrenom
audit-nick-remove = { $actor } ha tret el sobrenom de { $member }
audit-channel-create = { $actor } ha creat el canal { $channel }
audit-channel-create-private = { $actor } ha creat el canal privat { $channel }
audit-channel-create-voice = { $actor } ha creat el canal de veu { $channel }
audit-channel-create-private-voice = { $actor } ha creat el canal de veu privat { $channel }
audit-channel-update = { $actor } ha actualitzat { $channel }
audit-channel-delete = { $actor } ha eliminat el canal { $channel }
audit-category-create = { $actor } ha creat la categoria { $category }
audit-category-update = { $actor } ha actualitzat la categoria { $category }
audit-category-delete = { $actor } ha eliminat la categoria { $category }
audit-overwrite-create = { $actor } ha definit els permisos de { $target } a { $channel }
audit-overwrite-update = { $actor } ha canviat els permisos de { $target } a { $channel }
audit-overwrite-delete = { $actor } ha esborrat els permisos de { $target } a { $channel }
audit-channel-sync = { $actor } ha sincronitzat { $channel } amb { $category }
audit-channel-unsync = { $actor } ha desincronitzat { $channel } de la seva categoria
audit-message-pin = { $actor } ha fixat un missatge de { $author } a { $channel }
audit-message-unpin = { $actor } ha desfixat un missatge de { $author } a { $channel }
audit-pins-update = { $actor } ha canviat els missatges fixats de { $channel }
audit-message-delete = { $actor } ha eliminat un missatge de { $author } a { $channel }
audit-invite-create = { $count ->
    [one] { $actor } ha creat un enllaç d’invitació
   *[other] { $actor } ha creat { $count } enllaços d’invitació
}
audit-invite-delete = { $count ->
    [one] { $actor } ha revocat un enllaç d’invitació
   *[other] { $actor } ha revocat { $count } enllaços d’invitació
}
audit-keys-lockdown = { $actor } ha blocat la comunitat i n’ha renovat les claus
audit-keys-rotate = { $actor } ha renovat les claus de la comunitat
audit-voice-mute = { $actor } ha silenciat { $member } a { $channel }
audit-voice-unmute = { $actor } ha tornat a activar el micròfon de { $member } a { $channel }
audit-voice-deafen = { $actor } ha ensordit { $member } a { $channel }
audit-voice-undeafen = { $actor } ha tornat a activar l’àudio de { $member } a { $channel }
audit-voice-move = { $actor } ha mogut { $member } a { $channel }
audit-voice-disconnect = { $actor } ha desconnectat { $member } de { $channel }
audit-unknown = { $actor } ha fet un canvi

## Detalls, una línia cadascun

audit-view-chat = Text
audit-view-voice = Veu
audit-view-forum = Fòrum
audit-colour-none = cap
audit-detail-rename = Nom: { $old } → { $new }
audit-detail-name = Nom: { $new }
audit-detail-description = S’ha canviat la descripció
audit-detail-description-removed = S’ha tret la descripció
audit-detail-topic = Tema: { $topic }
audit-detail-topic-removed = S’ha tret el tema
audit-detail-icon-added = S’ha afegit la icona
audit-detail-icon-removed = S’ha tret la icona
audit-detail-icon-changed = S’ha canviat la icona
audit-detail-banner-added = S’ha afegit el bàner
audit-detail-banner-removed = S’ha tret el bàner
audit-detail-banner-changed = S’ha canviat el bàner
audit-detail-landing = Els nous membres comencen a { $channel }
audit-detail-landing-default = Els nous membres comencen al canal predeterminat
audit-detail-system-off = S’han desactivat els missatges d’entrada i sortida
audit-detail-system = Els missatges d’entrada i sortida van a { $channel }
audit-detail-system-default = Els missatges d’entrada i sortida van al canal predeterminat
audit-detail-relay-added = S’ha afegit el relé { $relay }
audit-detail-relay-removed = S’ha tret el relé { $relay }
audit-detail-voice-relay-added = S’ha afegit el relé de veu { $relay }
audit-detail-voice-relay-removed = S’ha tret el relé de veu { $relay }
audit-detail-recolour = Color: { $old } → { $new }
audit-detail-colour = Color: { $new }
audit-detail-permissions = Permisos: { $list }
audit-detail-granted = Concedits: { $list }
audit-detail-revoked = Revocats: { $list }
audit-detail-allowed = Permesos: { $list }
audit-detail-unallowed = Ja no permesos: { $list }
audit-detail-denied = Denegats: { $list }
audit-detail-undenied = Ja no denegats: { $list }
audit-detail-position = S’ha mogut a la llista
audit-detail-display = Es mostra per separat a la llista de membres
audit-detail-display-off = Ja no es mostra per separat a la llista de membres
audit-detail-mentionable = Qualsevol pot mencionar-lo
audit-detail-mentionable-off = Ja no el pot mencionar tothom
audit-detail-view = Tipus: { $old } → { $new }
audit-detail-private = S’ha fet privat
audit-detail-moved = S’ha mogut a { $category }
audit-detail-uncategorised = S’ha tret de la seva categoria
audit-detail-role-added = S’ha afegit { $role }
audit-detail-role-removed = S’ha tret { $role }
audit-detail-no-roles = No té cap rol
audit-detail-roles = Té { $roles }
audit-detail-renick = Sobrenom: { $old } → { $new }
audit-detail-nick-removed = Abans: { $old }
audit-detail-no-bans = Ningú no està vetat
audit-detail-bans = Vetats: { $members }
audit-detail-partial = El que hi havia abans es va compactar en renovar les claus de la comunitat, així que no se sap què va canviar.

## Quan va passar una entrada

audit-just-now = Ara mateix
audit-minutes-ago = { $count ->
    [one] Fa un minut
   *[other] Fa { $count } minuts
}
audit-today-at = Avui a les { $time }
audit-yesterday-at = Ahir a les { $time }
