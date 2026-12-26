### pt: machine-drafted, awaiting review by native speakers.

invite-label-title = Dar um nome a esta ligação
invite-label-text = Opcional. Um nome permite ver por que ligação as pessoas entram (por exemplo, “Reddit”, “Twitter”). Deixe em branco para saltar.
invite-label-create = Criar ligação
invite-label-placeholder = Nome (opcional)

invite-creating = A criar ligação...
invite-revoking = A revogar…
invite-privatizing = A tornar a comunidade privada
invite-privatized = A comunidade é agora privada
invite-privatize-failed = Não foi possível tornar privada

invite-public-title = Tornar a comunidade pública?
invite-public-text = Criar uma ligação de convite torna esta comunidade <b>pública</b>: qualquer pessoa com a ligação pode entrar. Pode torná-la privada outra vez mais tarde revogando todas as ligações.
invite-public-confirm = Tornar pública
invite-private-title = Tornar a comunidade privada?
invite-private-text = Revogar a última ligação de convite torna esta comunidade <b>privada</b> outra vez. Isto pode demorar alguns segundos.
invite-private-confirm = Tornar privada

invite-sending = { $count ->
    [0] A convidar { $count } pessoas…
    [one] A convidar { $count } pessoa…
    [many] A convidar { $count } de pessoas…
   *[other] A convidar { $count } pessoas…
}
invite-sent = { $count ->
    [0] { $count } pessoas convidadas!
    [one] { $count } pessoa convidada!
    [many] { $count } de pessoas convidadas!
   *[other] { $count } pessoas convidadas!
}
invite-partial = { $ok } convidadas, { $failed } falharam.

invite-public = Pública
invite-private = Privada

invite-public-tip = Qualquer pessoa com uma ligação pode entrar
invite-private-tip = Só por convite — sem ligações públicas
invite-view-others = { $count ->
    [0] Ver { $count } outros convites
    [one] Ver { $count } outro convite
    [many] Ver { $count } de outros convites
   *[other] Ver { $count } outros convites
}
invite-member-links = { $count ->
    [0] { $name } tem { $count } ligações de convite ativas
    [one] { $name } tem { $count } ligação de convite ativa
    [many] { $name } tem { $count } de ligações de convite ativas
   *[other] { $name } tem { $count } ligações de convite ativas
}
invite-none-yet = Ainda não há ligações ativas. Crie uma para começar a convidar.
invite-none-own = Ainda não tem ligações suas. Crie uma para começar a convidar.
invite-links-title = Ligações de convite
invite-links-text = Qualquer pessoa com uma ligação pode entrar. Revogue todas as ligações para voltar a ser privada.
invite-link-unlabelled = Convite · { $tail }
invite-link-joins = { $count ->
    [0] { $count } membros entraram por esta ligação
    [one] { $count } membro entrou por esta ligação
    [many] { $count } de membros entraram por esta ligação
   *[other] { $count } membros entraram por esta ligação
}
invite-copy-link = Copiar ligação
invite-revoke-link = Revogar ligação
invite-creating-short = A criar…
invite-create-link = Criar ligação de convite
invite-title = Convidar para { $name }
invite-lead = Traga pessoas para a sua comunidade.
invite-direct-title = Convites diretos
invite-direct-text = Escolha contactos para convidar ou cole um npub para adicionar alguém novo.
invite-send = Convidar { $count }
invite-done = Concluído
