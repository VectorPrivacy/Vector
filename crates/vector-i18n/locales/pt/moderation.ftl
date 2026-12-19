### pt: machine-drafted, awaiting review by native speakers.

## Header and tabs

moderation-title = Moderação
moderation-unnamed = Comunidade
moderation-epoch = Época { $epoch }
moderation-close = Fechar
moderation-tab-members = Membros
moderation-tab-policies = Políticas
moderation-search = Procurar membros...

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
moderation-raid-cohort = { $count } publicaram “{ $sample }”.
moderation-raid-burst = { $count } entraram com { $span } de diferença entre si.
moderation-raid-unticked = Começam desmarcados, por isso são os que estão a ser removidos.
moderation-publishing = A publicar. Deixe isto aberto até terminar.

## Counts across the top

moderation-stat-members = Membros
moderation-stat-trusted = Fiáveis
moderation-stat-staff = Equipa
moderation-stat-flagged = Sinalizados

## The member list

moderation-filter-all = Todos
moderation-filter-removing = A remover
moderation-filter-staying = A ficar
moderation-kept-note = Todos são mantidos por predefinição. Desmarque alguém para o cortar na próxima rotação.
moderation-no-match = Nenhum membro corresponde.
moderation-protected = Protegido
moderation-badge-owner = Proprietário
moderation-badge-you = Eu
moderation-badge-staff = Equipa
moderation-badge-regular = Habitual
moderation-badge-check = Verificar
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

moderation-staying = <b>{ $count }</b> a ficar
moderation-removing = <b>{ $count }</b> a remover
moderation-banlist = lista de banidos { $count }/{ $max }
moderation-revoke = { $count ->
    [0] Revogar { $count } convites
    [one] Revogar { $count } convite
    [many] Revogar { $count } de convites
   *[other] Revogar { $count } convites
}
moderation-no-invites = Sem ligações de convite
moderation-remove-rotate = Remover { $count } e rodar
moderation-rotate = Rodar chaves
moderation-ban-rotate-count = Banir { $count } e rodar
moderation-ban-rotate = Banir e rodar
moderation-banlist-full = { $room ->
    [one] A lista de banidos comporta { $max }; só { $room } lugar está livre. Rode antes as chaves: não tem limite.
    [many] A lista de banidos comporta { $max }; só { $room } de lugares estão livres. Rode antes as chaves: não tem limite.
   *[other] A lista de banidos comporta { $max }; só { $room } lugares estão livres. Rode antes as chaves: não tem limite.
}

## Confirming an action

moderation-revoke-title = Revogar todas as ligações de convite
moderation-revoke-text = { $count ->
    [0] Retirar todas as { $count } ligações de convite públicas? Quem tiver uma deixa de poder entrar. Os membros existentes não são afetados.
    [one] Retirar a ligação de convite pública? Quem a tiver deixa de poder entrar. Os membros existentes não são afetados.
    [many] Retirar todas as { $count } de ligações de convite públicas? Quem tiver uma deixa de poder entrar. Os membros existentes não são afetados.
   *[other] Retirar todas as { $count } ligações de convite públicas? Quem tiver uma deixa de poder entrar. Os membros existentes não são afetados.
}
moderation-remove-title = Remover membros e rodar
moderation-remove-text = { $count ->
    [0] Remover { $count } membros da comunidade e depois criar uma nova época que só os { $kept } restantes podem acompanhar. São retirados da lista de membros de todos e perdem o acesso, sem serem banidos.
    [one] Remover { $count } membro da comunidade e depois criar uma nova época que só os { $kept } restantes podem acompanhar. É retirado da lista de membros de todos e perde o acesso, sem ser banido.
    [many] Remover { $count } de membros da comunidade e depois criar uma nova época que só os { $kept } restantes podem acompanhar. São retirados da lista de membros de todos e perdem o acesso, sem serem banidos.
   *[other] Remover { $count } membros da comunidade e depois criar uma nova época que só os { $kept } restantes podem acompanhar. São retirados da lista de membros de todos e perdem o acesso, sem serem banidos.
}
moderation-remove-slow = Isto publica uma remoção por membro, por isso { $count } vão demorar algum tempo.
moderation-rotate-title = Rodar chaves
moderation-rotate-text = Cria uma nova época para todos os que estão atualmente na comunidade. Use isto quando uma ligação de convite foi divulgada mas os membros são todos genuínos.
moderation-links-live = { $count ->
    [0] { $count } ligações de convite ainda estão ativas. Quem tiver uma pode voltar a entrar logo a seguir. Revogue-as primeiro.
    [one] 1 ligação de convite ainda está ativa. Quem a tiver pode voltar a entrar logo a seguir. Revogue-a primeiro.
    [many] { $count } de ligações de convite ainda estão ativas. Quem tiver uma pode voltar a entrar logo a seguir. Revogue-as primeiro.
   *[other] { $count } ligações de convite ainda estão ativas. Quem tiver uma pode voltar a entrar logo a seguir. Revogue-as primeiro.
}
moderation-ban-title = Banir e rodar
moderation-ban-text = { $count ->
    [0] Banir { $count } membros e rodar as chaves à sua volta. São adicionados à lista de banidos, perdem todos os cargos e não podem voltar a entrar até serem desbanidos.
    [one] Banir { $count } membro e rodar as chaves à sua volta. É adicionado à lista de banidos, perde todos os cargos e não pode voltar a entrar até ser desbanido.
    [many] Banir { $count } de membros e rodar as chaves à sua volta. São adicionados à lista de banidos, perdem todos os cargos e não podem voltar a entrar até serem desbanidos.
   *[other] Banir { $count } membros e rodar as chaves à sua volta. São adicionados à lista de banidos, perdem todos os cargos e não podem voltar a entrar até serem desbanidos.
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
moderation-rotating = A rodar chaves…
moderation-banned = { $count } banidos e chaves rodadas.
moderation-removed = { $count } removidos e chaves rodadas.
moderation-removed-refused = { $count } removidos e chaves rodadas. { $refused } recusaram.
moderation-rotated = Chaves rodadas.
moderation-ban-failed = Não foi possível banir
moderation-ban-unrotated = Banido, mas as chaves NÃO foram rodadas
moderation-ban-unrotated-text = { $count ->
    [0] As { $count } contas estão banidas e não podem publicar. Ainda têm a chave atual e podem LER até haver uma rotação. Use Rodar chaves para concluir.
    [one] A { $count } conta está banida e não pode publicar. Ainda tem a chave atual e pode LER até haver uma rotação. Use Rodar chaves para concluir.
    [many] As { $count } de contas estão banidas e não podem publicar. Ainda têm a chave atual e podem LER até haver uma rotação. Use Rodar chaves para concluir.
   *[other] As { $count } contas estão banidas e não podem publicar. Ainda têm a chave atual e podem LER até haver uma rotação. Use Rodar chaves para concluir.
}
moderation-remove-failed = Não foi possível concluir a remoção
moderation-no-data = Sem dados de moderação.
