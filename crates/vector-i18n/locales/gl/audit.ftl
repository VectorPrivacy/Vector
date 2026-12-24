### gl: machine-drafted, awaiting review by native speakers.

audit-family-all = Todas as accións

audit-family-community = Comunidade

audit-family-roles = Roles

audit-family-members = Membros

audit-family-channels = Canles

audit-family-messages = Mensaxes

audit-family-voice = Voz

audit-someone = Alguén

audit-deleted-role = @rol-eliminado

audit-private-channel = #canle-privada

audit-unknown-category = descoñecida

audit-permission-unknown = Permiso { $bit }

audit-community-create = { $actor } creou a comunidade

audit-community-update = { $actor } cambiou os datos da comunidade

audit-roles-activate = { $actor } pasou a comunidade aos novos roles

audit-everyone-update = { $actor } cambiou o que pode facer { $role }

audit-role-create = { $actor } creou o rol { $role }

audit-role-update = { $actor } cambiou o rol { $role }

audit-role-delete = { $actor } eliminou o rol { $role }

audit-member-role-give = { $actor } deulle a { $member } o rol { $role }

audit-member-role-take = { $actor } quitoulle a { $member } o rol { $role }

audit-member-roles-update = { $actor } cambioulle os roles a { $member }

audit-member-ban = { $actor } vetou a { $member }

audit-member-unban = { $actor } retiroulle o veto a { $member }

audit-banlist-update = { $actor } cambiou a lista de vetos

audit-member-kick = { $actor } expulsou a { $member }

audit-member-timeout = { $actor } silenciou temporalmente a { $member }

audit-member-timeout-until = { $actor } silenciou temporalmente a { $member } ata { $until }

audit-member-timeout-remove = { $actor } retiroulle o silencio temporal a { $member }

audit-nick-set-own = { $actor } puxo { $nick } como alcume

audit-nick-set = { $actor } púxolle a { $member } o alcume { $nick }

audit-nick-remove-own = { $actor } quitou o seu alcume

audit-nick-remove = { $actor } quitoulle o alcume a { $member }

audit-channel-create = { $actor } creou a canle { $channel }

audit-channel-create-private = { $actor } creou a canle privada { $channel }

audit-channel-create-voice = { $actor } creou a canle de voz { $channel }

audit-channel-create-private-voice = { $actor } creou a canle de voz privada { $channel }

audit-channel-update = { $actor } cambiou a canle { $channel }

audit-channel-delete = { $actor } eliminou a canle { $channel }

audit-category-create = { $actor } creou a categoría { $category }

audit-category-update = { $actor } cambiou a categoría { $category }

audit-category-delete = { $actor } eliminou a categoría { $category }

audit-overwrite-create = { $actor } definiu os permisos de { $target } en { $channel }

audit-overwrite-update = { $actor } cambiou os permisos de { $target } en { $channel }

audit-overwrite-delete = { $actor } borrou os permisos de { $target } en { $channel }

audit-channel-sync = { $actor } sincronizou a canle { $channel } coa categoría { $category }

audit-channel-unsync = { $actor } deixou de sincronizar a canle { $channel } coa súa categoría

audit-message-pin = { $actor } fixou unha mensaxe de { $author } na canle { $channel }

audit-message-unpin = { $actor } deixou de fixar unha mensaxe de { $author } na canle { $channel }

audit-pins-update = { $actor } cambiou as mensaxes fixadas da canle { $channel }

audit-message-delete = { $actor } eliminou unha mensaxe de { $author } na canle { $channel }

audit-invite-create = { $count ->
    [one] { $actor } creou unha ligazón de convite
   *[other] { $actor } creou { $count } ligazóns de convite
}

audit-invite-delete = { $count ->
    [one] { $actor } revogou unha ligazón de convite
   *[other] { $actor } revogou { $count } ligazóns de convite
}

audit-keys-lockdown = { $actor } bloqueou a comunidade e renovou as súas chaves

audit-keys-rotate = { $actor } renovou as chaves da comunidade

audit-voice-mute = { $actor } silenciou a { $member } na canle { $channel }

audit-voice-unmute = { $actor } devolveulle a voz a { $member } na canle { $channel }

audit-voice-deafen = { $actor } enxordeceu a { $member } na canle { $channel }

audit-voice-undeafen = { $actor } devolveulle o son a { $member } na canle { $channel }

audit-voice-move = { $actor } moveu a { $member } á canle { $channel }

audit-voice-disconnect = { $actor } desconectou a { $member } da canle { $channel }

audit-unknown = { $actor } fixo un cambio

audit-view-chat = Texto

audit-view-voice = Voz

audit-view-forum = Foro

audit-colour-none = ningunha

audit-detail-rename = Nome: { $old } → { $new }

audit-detail-name = Nome: { $new }

audit-detail-description = Cambiou a descrición

audit-detail-description-removed = Quitou a descrición

audit-detail-topic = Tema: { $topic }

audit-detail-topic-removed = Quitou o tema

audit-detail-icon-added = Puxo unha icona

audit-detail-icon-removed = Quitou a icona

audit-detail-icon-changed = Cambiou a icona

audit-detail-banner-added = Puxo unha cabeceira

audit-detail-banner-removed = Quitou a cabeceira

audit-detail-banner-changed = Cambiou a cabeceira

audit-detail-landing = Os novos membros entran pola canle { $channel }

audit-detail-landing-default = Os novos membros entran pola canle predeterminada

audit-detail-system-off = Desactivou as mensaxes de entrada e saída

audit-detail-system = As mensaxes de entrada e saída van á canle { $channel }

audit-detail-system-default = As mensaxes de entrada e saída van á canle predeterminada

audit-detail-relay-added = Engadiu o relé { $relay }

audit-detail-relay-removed = Quitou o relé { $relay }

audit-detail-voice-relay-added = Engadiu o relé de voz { $relay }

audit-detail-voice-relay-removed = Quitou o relé de voz { $relay }

audit-detail-recolour = Cor: { $old } → { $new }

audit-detail-colour = Cor: { $new }

audit-detail-permissions = Permisos: { $list }

audit-detail-granted = Permisos dados: { $list }

audit-detail-revoked = Permisos quitados: { $list }

audit-detail-allowed = Permitido: { $list }

audit-detail-unallowed = Xa non se permite: { $list }

audit-detail-denied = Denegado: { $list }

audit-detail-undenied = Xa non se denega: { $list }

audit-detail-position = Cambiou a súa posición na lista

audit-detail-display = Móstrase á parte na lista de membros

audit-detail-display-off = Xa non se mostra á parte na lista de membros

audit-detail-mentionable = Calquera pode mencionalo

audit-detail-mentionable-off = Xa non o pode mencionar calquera

audit-detail-view = Tipo: { $old } → { $new }

audit-detail-private = Agora é privada

audit-detail-moved = Pasou á categoría { $category }

audit-detail-uncategorised = Saíu da súa categoría

audit-detail-role-added = Engadiu o rol { $role }

audit-detail-role-removed = Quitou o rol { $role }

audit-detail-no-roles = Sen roles

audit-detail-roles = Roles: { $roles }

audit-detail-renick = Alcume: { $old } → { $new }

audit-detail-nick-removed = Alcume anterior: { $old }

audit-detail-no-bans = Non hai ninguén na lista de vetos

audit-detail-bans = Lista de vetos: { $members }

audit-detail-partial = O historial anterior compactouse ao renovar as chaves da comunidade, así que non se sabe que cambiou.

audit-just-now = Agora mesmo

audit-minutes-ago = { $count ->
    [one] Hai un minuto
   *[other] Hai { $count } minutos
}

audit-today-at = Hoxe ás { $time }

audit-yesterday-at = Onte ás { $time }
