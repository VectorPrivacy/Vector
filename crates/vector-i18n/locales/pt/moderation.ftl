### pt: machine-drafted, awaiting review by native speakers.

## Header and tabs

moderation-title = Moderação
moderation-unnamed = Comunidade
moderation-epoch = Versão das chaves { $epoch }
moderation-close = Fechar
moderation-tab-members = Membros
moderation-tab-policies = Políticas
moderation-search = Pesquisar membros...

## Lengths of time, written short

moderation-ago-unknown = desconhecido
moderation-ago-seconds = { $count }s
moderation-ago-minutes = { $count }m
moderation-ago-hours = { $count }h
moderation-ago-days = { $count }d
moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) }a

## The raid warning

moderation-raid = { $count ->
    [0] Raid: { $count } contas sinalizadas.
    [one] Raid: { $count } conta sinalizada.
    [many] Raid: { $count } de contas sinalizadas.
   *[other] Raid: { $count } contas sinalizadas.
}
moderation-raid-cohort = { $count } escreveram “{ $sample }”.
moderation-raid-burst = { $count } entraram com menos de { $span } de diferença.
moderation-raid-unticked = Aparecem desmarcadas: são as contas que vão ser removidas.
moderation-publishing = A publicar. Deixe isto aberto até terminar.

## Counts across the top

moderation-stat-members = Membros
moderation-stat-trusted = Fiáveis
moderation-stat-staff = Equipa
moderation-stat-flagged = Sinalizados

## The member list

moderation-filter-all = Todos
moderation-filter-removing = Saem
moderation-filter-staying = Ficam
moderation-kept-note = Por predefinição, todos ficam. Desmarque alguém para que perca o acesso na próxima renovação das chaves.
moderation-no-match = Nenhum membro corresponde.
moderation-protected = Protegido
moderation-badge-owner = Proprietário
moderation-badge-you = Eu
moderation-badge-staff = Equipa
moderation-badge-regular = Habitual
moderation-badge-check = A verificar
moderation-meta-here = aqui há <b>{ $age }</b>
moderation-meta-age-unknown = antiguidade desconhecida
moderation-meta-messages = { $count ->
    [0] <b>{ $count }</b> msgs
    [one] <b>{ $count }</b> msg
    [many] <b>{ $count }</b> de msgs
   *[other] <b>{ $count }</b> msgs
}
moderation-meta-distinct = <b>{ $count }</b> distintas
moderation-meta-via = via { $label }

## The footer

moderation-staying = <b>{ $count }</b> ficam
moderation-removing = <b>{ $count }</b> saem
moderation-banlist = lista de banidos { $count }/{ $max }
moderation-revoke = { $count ->
    [0] Revogar { $count } convites
    [one] Revogar { $count } convite
    [many] Revogar { $count } de convites
   *[other] Revogar { $count } convites
}
moderation-no-invites = Sem ligações de convite
moderation-remove-rotate = Remover { $count } e renovar chaves
moderation-rotate = Renovar chaves
moderation-ban-rotate-count = Banir { $count } e renovar chaves
moderation-ban-rotate = Banir e renovar chaves
moderation-banlist-full = { $room ->
    [one] Na lista de banidos cabem { $max } e só resta { $room } lugar. É melhor renovar as chaves: aí não há limite.
   *[other] Na lista de banidos cabem { $max } e só restam { $room } lugares. É melhor renovar as chaves: aí não há limite.
}

## Confirming an action

moderation-revoke-title = Revogar todas as ligações de convite
moderation-revoke-text = { $count ->
    [one] Revogar a ligação pública de convite? Quem a tiver deixa de poder entrar. Os membros atuais não são afetados.
   *[other] Revogar as { $count } ligações públicas de convite? Quem tiver uma deixa de poder entrar. Os membros atuais não são afetados.
}
moderation-remove-title = Remover membros e renovar chaves
moderation-remove-text = { $count ->
    [one] { $count } membro sai da comunidade e as chaves são renovadas, para que só as { $kept } pessoas restantes continuem a ler. Desaparece da lista de membros e perde o acesso, mas não fica banido.
   *[other] { $count } membros saem da comunidade e as chaves são renovadas, para que só as { $kept } pessoas restantes continuem a ler. Desaparecem da lista de membros e perdem o acesso, mas não ficam banidos.
}
moderation-remove-slow = É preciso publicar uma remoção por membro, por isso com { $count } vai demorar um pouco.
moderation-rotate-title = Renovar chaves
moderation-rotate-text = Renova as chaves para todos os membros atuais. Use isto se uma ligação de convite tiver sido divulgada, mas todos os membros forem de confiança.
moderation-links-live = { $count ->
    [one] Ainda há 1 ligação de convite ativa. Quem a tiver pode voltar a entrar logo a seguir. Revogue-a primeiro.
   *[other] Ainda há { $count } ligações de convite ativas. Quem tiver uma pode voltar a entrar logo a seguir. Revogue-as primeiro.
}
moderation-ban-title = Banir e renovar chaves
moderation-ban-text = { $count ->
    [one] { $count } membro é banido e as chaves são renovadas sem o incluir. Passa para a lista de banidos, perde todos os cargos e não pode voltar a entrar até lhe ser retirado o banimento.
   *[other] { $count } membros são banidos e as chaves são renovadas sem os incluir. Passam para a lista de banidos, perdem todos os cargos e não podem voltar a entrar até lhes ser retirado o banimento.
}

## Progress and results

moderation-revoking = A revogar ligações de convite…
moderation-revoked = { $count ->
    [0] { $count } ligações de convite revogadas
    [one] { $count } ligação de convite revogada
    [many] { $count } de ligações de convite revogadas
   *[other] { $count } ligações de convite revogadas
}
moderation-revoked-some = { $count } revogadas, { $failed } falharam
moderation-revoke-failed = Não foi possível revogar
moderation-banning = A banir { $count }…
moderation-removing-progress = A remover { $done }/{ $total }
moderation-removing-percent = { $percent }% — deixe isto aberto até terminar.
moderation-rotating = A renovar chaves…
moderation-banned = { $count } banidos e chaves renovadas.
moderation-removed = { $count } removidos e chaves renovadas.
moderation-removed-refused = { $count } removidos e chaves renovadas. Não foi possível remover { $refused }.
moderation-rotated = Chaves renovadas.
moderation-ban-failed = Não foi possível banir
moderation-ban-unrotated = Banimento aplicado, mas as chaves NÃO foram renovadas
moderation-ban-unrotated-text = { $count ->
    [one] A conta ({ $count }) está banida e não pode escrever, mas ainda tem a chave atual e pode LER até as chaves serem renovadas. Use “Renovar chaves” para concluir.
   *[other] As { $count } contas estão banidas e não podem escrever, mas ainda têm a chave atual e podem LER até as chaves serem renovadas. Use “Renovar chaves” para concluir.
}
moderation-remove-failed = Não foi possível concluir a remoção
moderation-no-data = Sem dados de moderação.
