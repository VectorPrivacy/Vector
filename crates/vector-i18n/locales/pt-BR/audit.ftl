### pt-BR: machine-drafted, awaiting review by native speakers.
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

# The actor, when the entry doesn't say who
audit-someone = Alguém
audit-deleted-role = um cargo excluído
audit-private-channel = um canal privado
audit-unknown-category = uma categoria
# $bit is the number of a permission this version doesn't know.
audit-permission-unknown = Permissão { $bit }

## Sentences. $actor is who did it.

audit-community-create = { $actor } criou a comunidade
audit-community-update = { $actor } atualizou a comunidade
audit-roles-activate = { $actor } mudou a comunidade para os novos cargos
# $role is @everyone.
audit-everyone-update = { $actor } mudou o que { $role } pode fazer
audit-role-create = { $actor } criou o cargo { $role }
audit-role-update = { $actor } atualizou o cargo { $role }
audit-role-delete = { $actor } excluiu o cargo { $role }
audit-member-role-give = { $actor } deu o cargo { $role } a { $member }
audit-member-role-take = { $actor } tirou { $role } de { $member }
audit-member-roles-update = { $actor } mudou os cargos de { $member }
audit-member-ban = { $actor } baniu { $member }
audit-member-unban = { $actor } desbaniu { $member }
audit-banlist-update = { $actor } atualizou a lista de banidos
audit-member-kick = { $actor } expulsou { $member }
audit-member-timeout = { $actor } colocou { $member } de castigo
audit-member-timeout-until = { $actor } colocou { $member } de castigo até { $until }
audit-member-timeout-remove = { $actor } removeu o castigo de { $member }
audit-nick-set-own = { $actor } definiu o próprio apelido como { $nick }
audit-nick-set = { $actor } definiu o apelido de { $member } como { $nick }
audit-nick-remove-own = { $actor } removeu o próprio apelido
audit-nick-remove = { $actor } removeu o apelido de { $member }
audit-channel-create = { $actor } criou o canal { $channel }
audit-channel-create-private = { $actor } criou o canal privado { $channel }
audit-channel-create-voice = { $actor } criou o canal de voz { $channel }
audit-channel-create-private-voice = { $actor } criou o canal de voz privado { $channel }
audit-channel-update = { $actor } atualizou { $channel }
audit-channel-delete = { $actor } excluiu o canal { $channel }
audit-category-create = { $actor } criou a categoria { $category }
audit-category-update = { $actor } atualizou a categoria { $category }
audit-category-delete = { $actor } excluiu a categoria { $category }
audit-overwrite-create = { $actor } definiu permissões para { $target } em { $channel }
audit-overwrite-update = { $actor } mudou as permissões de { $target } em { $channel }
audit-overwrite-delete = { $actor } limpou as permissões de { $target } em { $channel }
audit-channel-sync = { $actor } sincronizou { $channel } com { $category }
audit-channel-unsync = { $actor } dessincronizou { $channel } da categoria
audit-message-pin = { $actor } fixou uma mensagem de { $author } em { $channel }
audit-message-unpin = { $actor } desafixou uma mensagem de { $author } em { $channel }
audit-pins-update = { $actor } mudou as mensagens fixadas em { $channel }
audit-message-delete = { $actor } excluiu uma mensagem de { $author } em { $channel }
# $count how many links.
audit-invite-create = { $count ->
    [one] { $actor } criou um link de convite
   *[other] { $actor } criou { $count } links de convite
}
# $count how many links.
audit-invite-delete = { $count ->
    [one] { $actor } revogou um link de convite
   *[other] { $actor } revogou { $count } links de convite
}
audit-keys-lockdown = { $actor } trancou a comunidade e trocou as chaves dela
audit-keys-rotate = { $actor } trocou as chaves da comunidade
audit-voice-mute = { $actor } silenciou { $member } em { $channel }
audit-voice-unmute = { $actor } reativou o microfone de { $member } em { $channel }
audit-voice-deafen = { $actor } ensurdeceu { $member } em { $channel }
audit-voice-undeafen = { $actor } reativou o áudio de { $member } em { $channel }
audit-voice-move = { $actor } moveu { $member } para { $channel }
audit-voice-disconnect = { $actor } desconectou { $member } de { $channel }
# For an action this version doesn't know.
audit-unknown = { $actor } fez uma alteração

## Details, one line each

audit-view-chat = Texto
audit-view-voice = Voz
audit-view-forum = Fórum
# A role's colour when it has none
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
# $channel is where new members start.
audit-detail-landing = Novos membros começam em { $channel }
audit-detail-landing-default = Novos membros começam no canal padrão
audit-detail-system-off = Desativou as mensagens de entrada e saída
audit-detail-system = As mensagens de entrada e saída vão para { $channel }
audit-detail-system-default = As mensagens de entrada e saída vão para o canal padrão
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
audit-detail-unallowed = Não mais permitidas: { $list }
audit-detail-denied = Negadas: { $list }
audit-detail-undenied = Não mais negadas: { $list }
audit-detail-position = Mudou a posição na lista
audit-detail-display = Exibido separadamente na lista de membros
audit-detail-display-off = Não é mais exibido separadamente na lista de membros
audit-detail-mentionable = Qualquer pessoa pode mencionar
audit-detail-mentionable-off = Não pode mais ser mencionado por todos
# $old is the channel's type before, $new after: Text, Voice or Forum.
audit-detail-view = Tipo: { $old } → { $new }
audit-detail-private = Tornou privado
audit-detail-moved = Movido para { $category }
audit-detail-uncategorised = Tirado da categoria
audit-detail-role-added = Adicionou { $role }
audit-detail-role-removed = Removeu { $role }
audit-detail-no-roles = Sem cargos
audit-detail-roles = Tem { $roles }
audit-detail-renick = Apelido: { $old } → { $new }
audit-detail-nick-removed = Era { $old }
audit-detail-no-bans = Ninguém está banido
audit-detail-bans = Banidos: { $members }
audit-detail-partial = O que veio antes disso foi compactado quando as chaves da comunidade foram trocadas, então não se sabe o que mudou.

## When an entry happened

audit-just-now = Agora mesmo
# $count is how many minutes ago.
audit-minutes-ago = { $count ->
    [one] Há um minuto
   *[other] Há { $count } minutos
}
audit-today-at = Hoje às { $time }
audit-yesterday-at = Ontem às { $time }
