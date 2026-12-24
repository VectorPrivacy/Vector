### pt-BR: machine-drafted, awaiting review by native speakers.

## Header and tabs

# Shown over the community's name, in capitals
moderation-title = Moderação
# Stands in for a community with no name
moderation-unnamed = Comunidade
# $epoch is the community's key generation, a number.
moderation-epoch = Versão das chaves { $epoch }
moderation-close = Fechar
moderation-tab-members = Membros
moderation-tab-policies = Políticas
moderation-search = Pesquisar membros...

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
moderation-raid-burst = { $count } entraram com menos de { $span } de diferença.
moderation-raid-unticked = Aparecem desmarcadas: são as contas que serão removidas.
moderation-publishing = Publicando. Deixe isto aberto até terminar.

## Counts across the top, shown in capitals

moderation-stat-members = Membros
moderation-stat-trusted = Confiáveis
moderation-stat-staff = Equipe
moderation-stat-flagged = Sinalizados

## The member list

moderation-filter-all = Todos
moderation-filter-removing = Saem
moderation-filter-staying = Ficam
moderation-kept-note = Por padrão, todos ficam. Desmarque alguém para que perca o acesso na próxima troca de chaves.
moderation-no-match = Nenhum membro corresponde.
# A member's protection, when the reason isn't given
moderation-protected = Protegido
# Badges beside a member, shown in capitals
moderation-badge-owner = Dono
moderation-badge-you = Você
moderation-badge-staff = Equipe
moderation-badge-regular = Frequente
moderation-badge-check = A verificar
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
moderation-staying = <b>{ $count }</b> ficam
# $count is how many members are being removed. The <b> part is emphasised.
moderation-removing = <b>{ $count }</b> saem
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
moderation-remove-rotate = Remover { $count } e trocar chaves
moderation-rotate = Trocar chaves
# $count is how many members are being banned.
moderation-ban-rotate-count = Banir { $count } e trocar chaves
moderation-ban-rotate = Banir e trocar chaves
# $max is the most the banlist holds, $room how many places are left.
moderation-banlist-full = { $room ->
    [one] Na lista de banidos cabem { $max } e só resta { $room } vaga. Melhor trocar as chaves: aí não tem limite.
   *[other] Na lista de banidos cabem { $max } e só restam { $room } vagas. Melhor trocar as chaves: aí não tem limite.
}

## Confirming an action

moderation-revoke-title = Revogar todos os links de convite
# $count is how many public invite links there are.
moderation-revoke-text = { $count ->
    [one] Revogar o link público de convite? Quem o tiver não poderá mais entrar. Nada muda para os membros atuais.
   *[other] Revogar os { $count } links públicos de convite? Quem tiver um deles não poderá mais entrar. Nada muda para os membros atuais.
}
moderation-remove-title = Remover membros e trocar chaves
# $count is how many members are removed, $kept how many remain.
moderation-remove-text = { $count ->
    [one] { $count } membro sai da comunidade e as chaves são trocadas, para que só as { $kept } pessoas restantes continuem lendo. Ele some da lista de membros e perde o acesso, mas não fica banido.
   *[other] { $count } membros saem da comunidade e as chaves são trocadas, para que só as { $kept } pessoas restantes continuem lendo. Eles somem da lista de membros e perdem o acesso, mas não ficam banidos.
}
# $count is how many members are removed.
moderation-remove-slow = É preciso publicar uma remoção por membro, então com { $count } vai demorar um pouco.
moderation-rotate-title = Rotacionar chaves
moderation-rotate-text = Troca as chaves para todos os membros atuais. Use se um link de convite vazou, mas todos os membros são de confiança.
# $count is how many invite links still work.
moderation-links-live = { $count ->
    [one] Ainda há 1 link de convite ativo. Quem o tiver pode entrar de novo logo depois disso. Revogue-o antes.
   *[other] Ainda há { $count } links de convite ativos. Quem tiver um deles pode entrar de novo logo depois disso. Revogue-os antes.
}
moderation-ban-title = Banir e trocar chaves
# $count is how many members are banned.
moderation-ban-text = { $count ->
    [one] { $count } membro é banido e as chaves são trocadas sem incluí-lo. Ele vai para a lista de banidos, perde todos os cargos e não pode entrar de novo até ser desbanido.
   *[other] { $count } membros são banidos e as chaves são trocadas sem incluí-los. Eles vão para a lista de banidos, perdem todos os cargos e não podem entrar de novo até serem desbanidos.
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
moderation-rotating = Trocando chaves…
# $count is how many members were banned.
moderation-banned = { $count } banidos. Chaves trocadas.
# $count is how many members were removed.
moderation-removed = { $count } removidos. Chaves trocadas.
# $count is how many members were removed, $refused how many refused it.
moderation-removed-refused = { $count } removidos. Chaves trocadas. Não foi possível remover { $refused }.
moderation-rotated = Chaves trocadas.
moderation-ban-failed = Não foi possível banir
moderation-ban-unrotated = Banimento aplicado, mas as chaves NÃO foram trocadas
# $count is how many were banned.
moderation-ban-unrotated-text = { $count ->
    [one] A conta ({ $count }) está banida e não pode escrever, mas ainda tem a chave atual e pode LER até as chaves serem trocadas. Use "Trocar chaves" para terminar.
   *[other] As { $count } contas estão banidas e não podem escrever, mas ainda têm a chave atual e podem LER até as chaves serem trocadas. Use "Trocar chaves" para terminar.
}
moderation-remove-failed = Não foi possível concluir a remoção
moderation-no-data = Sem dados de moderação.
