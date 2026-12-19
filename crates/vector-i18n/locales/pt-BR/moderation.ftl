### pt-BR: machine-drafted, awaiting review by native speakers.

## Header and tabs

# Shown over the community's name, in capitals
moderation-title = Moderação
# Stands in for a community with no name
moderation-unnamed = Comunidade
# $epoch is the community's key generation, a number.
moderation-epoch = Época { $epoch }
moderation-close = Fechar
moderation-tab-members = Membros
moderation-tab-policies = Políticas
moderation-search = Buscar membros...

## Lengths of time, written short: 5s, 3m, 2h, 4d, 1.5y

moderation-ago-unknown = desconhecido
# $count is a number of seconds.
moderation-ago-seconds = { $count }s
# $count is a number of minutes.
moderation-ago-minutes = { $count }min
# $count is a number of hours.
moderation-ago-hours = { $count }h
# $count is a number of days.
moderation-ago-days = { $count }d
# $count is a number of years, with one decimal place.
moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) }a

## The raid warning

# $count is how many accounts look like raiders.
moderation-raid = { $count ->
    [one] Raid: { $count } conta sinalizada.
    [many] Raid: { $count } de contas sinalizadas.
   *[other] Raid: { $count } contas sinalizadas.
}
# $count is how many accounts posted the same thing, $sample the start of what they posted.
moderation-raid-cohort = { $count } postaram “{ $sample }”.
# $count is how many joined, $span how close together, such as 3m.
moderation-raid-burst = { $count } entraram com { $span } de diferença entre si.
moderation-raid-unticked = Elas começam desmarcadas, então são as que serão removidas.
moderation-publishing = Publicando. Deixe isto aberto até terminar.

## Counts across the top, shown in capitals

moderation-stat-members = Membros
moderation-stat-trusted = Confiáveis
moderation-stat-staff = Equipe
moderation-stat-flagged = Sinalizados

## The member list

moderation-filter-all = Todos
moderation-filter-removing = Removendo
moderation-filter-staying = Ficando
moderation-kept-note = Todos são mantidos por padrão. Desmarque alguém para cortá-lo na próxima rotação.
moderation-no-match = Nenhum membro corresponde.
# A member's protection, when the reason isn't given
moderation-protected = Protegido
# Badges beside a member, shown in capitals
moderation-badge-owner = Dono
moderation-badge-you = Você
moderation-badge-staff = Equipe
moderation-badge-regular = Frequente
moderation-badge-check = Verificar
# How long a member has been here. $age is short, such as 3d. The <b> part is emphasised.
moderation-meta-here = aqui há <b>{ $age }</b>
moderation-meta-age-unknown = tempo desconhecido
# How many messages a member has sent. The <b> part is emphasised.
moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> msg
    [many] <b>{ $count }</b> de msgs
   *[other] <b>{ $count }</b> msgs
}
# How many of a member's messages differ from each other. The <b> part is emphasised.
moderation-meta-distinct = <b>{ $count }</b> distintas
# $label is the name of the invite link they joined through.
moderation-meta-via = via { $label }

## The footer

# $count is how many members stay. The <b> part is emphasised.
moderation-staying = <b>{ $count }</b> ficando
# $count is how many members are being removed. The <b> part is emphasised.
moderation-removing = <b>{ $count }</b> removendo
# How full the banlist is. $count is how many are banned, $max the most it holds.
moderation-banlist = lista de banidos { $count }/{ $max }
# $count is how many live invite links there are.
moderation-revoke = { $count ->
    [one] Revogar { $count } convite
    [many] Revogar { $count } de convites
   *[other] Revogar { $count } convites
}
moderation-no-invites = Nenhum link de convite
# $count is how many members are being removed.
moderation-remove-rotate = Remover { $count } e rotacionar
moderation-rotate = Rotacionar chaves
# $count is how many members are being banned.
moderation-ban-rotate-count = Banir { $count } e rotacionar
moderation-ban-rotate = Banir e rotacionar
# $max is the most the banlist holds, $room how many places are left.
moderation-banlist-full = { $room ->
    [one] A lista de banidos comporta { $max }; só { $room } vaga está livre. Rotacione em vez disso: não tem limite.
    [many] A lista de banidos comporta { $max }; só { $room } de vagas estão livres. Rotacione em vez disso: não tem limite.
   *[other] A lista de banidos comporta { $max }; só { $room } vagas estão livres. Rotacione em vez disso: não tem limite.
}

## Confirming an action

moderation-revoke-title = Revogar todos os links de convite
# $count is how many public invite links there are.
moderation-revoke-text = { $count ->
    [one] Desativar o link de convite público? Quem o tiver não poderá mais entrar. Os membros atuais não são afetados.
    [many] Desativar todos os { $count } links de convite públicos? Quem tiver um deles não poderá mais entrar. Os membros atuais não são afetados.
   *[other] Desativar todos os { $count } links de convite públicos? Quem tiver um deles não poderá mais entrar. Os membros atuais não são afetados.
}
moderation-remove-title = Remover membros e rotacionar
# $count is how many members are removed, $kept how many remain.
moderation-remove-text = { $count ->
    [one] Remover { $count } membro da comunidade e depois criar uma nova época que só os { $kept } restantes conseguem acompanhar. Ele sai da lista de membros de todos e perde o acesso, sem ser banido.
    [many] Remover { $count } de membros da comunidade e depois criar uma nova época que só os { $kept } restantes conseguem acompanhar. Eles saem da lista de membros de todos e perdem o acesso, sem serem banidos.
   *[other] Remover { $count } membros da comunidade e depois criar uma nova época que só os { $kept } restantes conseguem acompanhar. Eles saem da lista de membros de todos e perdem o acesso, sem serem banidos.
}
# $count is how many members are removed.
moderation-remove-slow = Isso publica uma remoção por membro, então { $count } vai demorar um pouco.
moderation-rotate-title = Rotacionar chaves
moderation-rotate-text = Cria uma nova época para todos que estão na comunidade agora. Use quando um link de convite vazou mas os membros são todos legítimos.
# $count is how many invite links still work.
moderation-links-live = { $count ->
    [one] 1 link de convite ainda está ativo. Quem o tiver pode entrar de novo logo após isto. Revogue-o primeiro.
    [many] { $count } de links de convite ainda estão ativos. Quem tiver um deles pode entrar de novo logo após isto. Revogue-os primeiro.
   *[other] { $count } links de convite ainda estão ativos. Quem tiver um deles pode entrar de novo logo após isto. Revogue-os primeiro.
}
moderation-ban-title = Banir e rotacionar
# $count is how many members are banned.
moderation-ban-text = { $count ->
    [one] Banir { $count } membro e rotacionar as chaves ao redor dele. Ele é adicionado à lista de banidos, perde qualquer cargo e não pode entrar de novo até ser desbanido.
    [many] Banir { $count } de membros e rotacionar as chaves ao redor deles. Eles são adicionados à lista de banidos, perdem qualquer cargo e não podem entrar de novo até serem desbanidos.
   *[other] Banir { $count } membros e rotacionar as chaves ao redor deles. Eles são adicionados à lista de banidos, perdem qualquer cargo e não podem entrar de novo até serem desbanidos.
}

## Progress and results

moderation-revoking = Revogando links de convite…
# $count is how many links were revoked.
moderation-revoked = { $count ->
    [one] { $count } link de convite revogado
    [many] { $count } de links de convite revogados
   *[other] { $count } links de convite revogados
}
# $count is how many were revoked, $failed how many couldn't be.
moderation-revoked-some = { $count } revogados, { $failed } falharam
moderation-revoke-failed = Não foi possível revogar
# $count is how many members are being banned.
moderation-banning = Banindo { $count }…
# $done is how many have been removed so far, $total how many in all.
moderation-removing-progress = Removendo { $done }/{ $total }
# $percent is how far it has got.
moderation-removing-percent = { $percent }% — deixe isto aberto até terminar.
moderation-rotating = Rotacionando chaves…
# $count is how many members were banned.
moderation-banned = { $count } banidos. Chaves rotacionadas.
# $count is how many members were removed.
moderation-removed = { $count } removidos. Chaves rotacionadas.
# $count is how many members were removed, $refused how many refused it.
moderation-removed-refused = { $count } removidos. Chaves rotacionadas. { $refused } recusaram.
moderation-rotated = Chaves rotacionadas.
moderation-ban-failed = Não foi possível banir
moderation-ban-unrotated = Banido, mas as chaves NÃO foram rotacionadas
# $count is how many were banned.
moderation-ban-unrotated-text = { $count ->
    [one] A { $count } conta está banida e não pode postar. Ela ainda tem a chave atual e pode LER até uma rotação ser concluída. Use Rotacionar chaves para terminar.
    [many] As { $count } de contas estão banidas e não podem postar. Elas ainda têm a chave atual e podem LER até uma rotação ser concluída. Use Rotacionar chaves para terminar.
   *[other] As { $count } contas estão banidas e não podem postar. Elas ainda têm a chave atual e podem LER até uma rotação ser concluída. Use Rotacionar chaves para terminar.
}
moderation-remove-failed = Não foi possível concluir a remoção
moderation-no-data = Sem dados de moderação.
