### pt: machine-drafted, awaiting review by native speakers.
### A community's Audit Log: each entry as a sentence, the details it opens to, and the filter.

## The filter

audit-family-all = Todas as ações
audit-family-community = Comunidade
audit-family-roles = Cargos
audit-family-members = Membros
audit-family-channels = Canais
audit-family-messages = Mensagens
audit-family-voice = Voz

## Names standing in for what can't be named

audit-someone = Alguém
audit-deleted-role = um cargo eliminado
audit-private-channel = um canal privado
audit-unknown-category = uma categoria
audit-permission-unknown = Permissão { $bit }

## Sentences

audit-community-create = { $actor } criou a comunidade
audit-community-update = { $actor } atualizou a comunidade
audit-roles-activate = { $actor } mudou a comunidade para os novos cargos
audit-everyone-update = { $actor } alterou o que { $role } pode fazer
audit-role-create = { $actor } criou o cargo { $role }
audit-role-update = { $actor } atualizou o cargo { $role }
audit-role-delete = { $actor } eliminou o cargo { $role }
audit-member-role-give = { $actor } atribuiu o cargo { $role } a { $member }
audit-member-role-take = { $actor } retirou { $role } a { $member }
audit-member-roles-update = { $actor } alterou os cargos de { $member }
audit-member-ban = { $actor } baniu { $member }
audit-member-unban = { $actor } desbaniu { $member }
audit-banlist-update = { $actor } atualizou a lista de banidos
audit-member-kick = { $actor } expulsou { $member }
audit-member-timeout = { $actor } suspendeu { $member }
audit-member-timeout-until = { $actor } suspendeu { $member } até { $until }
audit-member-timeout-remove = { $actor } levantou a suspensão de { $member }
audit-nick-set-own = { $actor } definiu a sua alcunha como { $nick }
audit-nick-set = { $actor } definiu a alcunha de { $member } como { $nick }
audit-nick-remove-own = { $actor } removeu a sua alcunha
audit-nick-remove = { $actor } removeu a alcunha de { $member }
audit-channel-create = { $actor } criou o canal { $channel }
audit-channel-create-private = { $actor } criou o canal privado { $channel }
audit-channel-create-voice = { $actor } criou o canal de voz { $channel }
audit-channel-create-private-voice = { $actor } criou o canal de voz privado { $channel }
audit-channel-update = { $actor } atualizou { $channel }
audit-channel-delete = { $actor } eliminou o canal { $channel }
audit-category-create = { $actor } criou a categoria { $category }
audit-category-update = { $actor } atualizou a categoria { $category }
audit-category-delete = { $actor } eliminou a categoria { $category }
audit-overwrite-create = { $actor } definiu permissões para { $target } em { $channel }
audit-overwrite-update = { $actor } alterou as permissões de { $target } em { $channel }
audit-overwrite-delete = { $actor } limpou as permissões de { $target } em { $channel }
audit-channel-sync = { $actor } sincronizou { $channel } com { $category }
audit-channel-unsync = { $actor } dessincronizou { $channel } da sua categoria
audit-message-pin = { $actor } fixou uma mensagem de { $author } em { $channel }
audit-message-unpin = { $actor } desafixou uma mensagem de { $author } em { $channel }
audit-pins-update = { $actor } alterou as mensagens fixadas em { $channel }
audit-message-delete = { $actor } eliminou uma mensagem de { $author } em { $channel }
audit-invite-create = { $count ->
    [0] { $actor } criou { $count } ligações de convite
    [one] { $actor } criou uma ligação de convite
    [many] { $actor } criou { $count } de ligações de convite
   *[other] { $actor } criou { $count } ligações de convite
}
audit-invite-delete = { $count ->
    [0] { $actor } revogou { $count } ligações de convite
    [one] { $actor } revogou uma ligação de convite
    [many] { $actor } revogou { $count } de ligações de convite
   *[other] { $actor } revogou { $count } ligações de convite
}
audit-keys-lockdown = { $actor } bloqueou a comunidade e renovou as chaves
audit-keys-rotate = { $actor } renovou as chaves da comunidade
audit-voice-mute = { $actor } silenciou { $member } em { $channel }
audit-voice-unmute = { $actor } deixou de silenciar { $member } em { $channel }
audit-voice-deafen = { $actor } ensurdeceu { $member } em { $channel }
audit-voice-undeafen = { $actor } deixou de ensurdecer { $member } em { $channel }
audit-voice-move = { $actor } moveu { $member } para { $channel }
audit-voice-disconnect = { $actor } desligou { $member } de { $channel }
audit-unknown = { $actor } fez uma alteração

## Details, one line each

audit-view-chat = Texto
audit-view-voice = Voz
audit-view-forum = Fórum
audit-colour-none = nenhuma
audit-detail-rename = Nome: { $old } → { $new }
audit-detail-name = Nome: { $new }
audit-detail-description = Alterou a descrição
audit-detail-description-removed = Removeu a descrição
audit-detail-topic = Assunto: { $topic }
audit-detail-topic-removed = Removeu o assunto
audit-detail-icon-added = Adicionou o ícone
audit-detail-icon-removed = Removeu o ícone
audit-detail-icon-changed = Alterou o ícone
audit-detail-banner-added = Adicionou o banner
audit-detail-banner-removed = Removeu o banner
audit-detail-banner-changed = Alterou o banner
audit-detail-landing = Os novos membros começam em { $channel }
audit-detail-landing-default = Os novos membros começam no canal predefinido
audit-detail-system-off = Desativou as mensagens de entrada e saída
audit-detail-system = As mensagens de entrada e saída vão para { $channel }
audit-detail-system-default = As mensagens de entrada e saída vão para o canal predefinido
audit-detail-relay-added = Adicionou o relay { $relay }
audit-detail-relay-removed = Removeu o relay { $relay }
audit-detail-voice-relay-added = Adicionou o relay de voz { $relay }
audit-detail-voice-relay-removed = Removeu o relay de voz { $relay }
audit-detail-recolour = Cor: { $old } → { $new }
audit-detail-colour = Cor: { $new }
audit-detail-permissions = Permissões: { $list }
audit-detail-granted = Concedidas: { $list }
audit-detail-revoked = Revogadas: { $list }
audit-detail-allowed = Permitidas: { $list }
audit-detail-unallowed = Já não permitidas: { $list }
audit-detail-denied = Negadas: { $list }
audit-detail-undenied = Já não negadas: { $list }
audit-detail-position = Mudou-o de posição na lista
audit-detail-display = Mostrado em separado na lista de membros
audit-detail-display-off = Já não é mostrado em separado na lista de membros
audit-detail-mentionable = Qualquer pessoa pode mencioná-lo
audit-detail-mentionable-off = Já não pode ser mencionado por todos
audit-detail-view = Tipo: { $old } → { $new }
audit-detail-private = Tornou-o privado
audit-detail-moved = Movido para { $category }
audit-detail-uncategorised = Retirado da sua categoria
audit-detail-role-added = Adicionou { $role }
audit-detail-role-removed = Removeu { $role }
audit-detail-no-roles = Sem cargos
audit-detail-roles = Tem { $roles }
audit-detail-renick = Alcunha: { $old } → { $new }
audit-detail-nick-removed = Antes: { $old }
audit-detail-no-bans = Ninguém está banido
audit-detail-bans = Banidos: { $members }
audit-detail-partial = O que veio antes disto foi compactado quando as chaves da comunidade foram renovadas, por isso não se sabe o que alterou.

## When an entry happened

audit-just-now = Agora mesmo
audit-minutes-ago = { $count ->
    [0] Há { $count } minutos
    [one] Há um minuto
    [many] Há { $count } de minutos
   *[other] Há { $count } minutos
}
audit-today-at = Hoje às { $time }
audit-yesterday-at = Ontem às { $time }
