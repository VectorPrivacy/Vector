### pt-BR: machine-drafted, awaiting review by native speakers.

## Naming a new invite link

invite-label-title = Dê um nome a este link
invite-label-text = Opcional. Um nome permite ver por qual link as pessoas entram (ex.: "Reddit", "Twitter"). Deixe em branco para pular.
invite-label-create = Criar link
invite-label-placeholder = Nome (opcional)

## Progress

invite-creating = Criando link...
invite-revoking = Revogando…
invite-privatizing = Tornando a comunidade privada
invite-privatized = A comunidade agora é privada
invite-privatize-failed = Não foi possível tornar privada

## Making a community public or private through its links

invite-public-title = Tornar a comunidade pública?
# <b> is bold.
invite-public-text = Criar um link de convite torna esta comunidade <b>pública</b>: qualquer pessoa com o link pode entrar. Você pode torná-la privada de novo depois, revogando todos os links.
invite-public-confirm = Tornar pública
invite-private-title = Tornar a comunidade privada?
# <b> is bold.
invite-private-text = Revogar o último link de convite torna esta comunidade <b>privada</b> de novo. Isso pode levar alguns segundos.
invite-private-confirm = Tornar privada

## Inviting people directly

# $count is how many people are being invited.
invite-sending = { $count ->
    [one] Convidando { $count } pessoa…
    [many] Convidando { $count } de pessoas…
   *[other] Convidando { $count } pessoas…
}
# $count is how many people were invited.
invite-sent = { $count ->
    [one] { $count } pessoa convidada!
    [many] { $count } de pessoas convidadas!
   *[other] { $count } pessoas convidadas!
}
# $ok is how many invites went out and $failed how many didn't.
invite-partial = { $ok } convidados, { $failed } falharam.

## A community link's visibility tag. Shown in capitals.

invite-public = Pública
invite-private = Privada

## The invite screen

invite-public-tip = Qualquer pessoa com um link pode entrar
invite-private-tip = Somente por convite — sem links públicos
# $count is how many invite links other members made.
invite-view-others = { $count ->
    [one] Ver { $count } outro convite
    [many] Ver { $count } de outros convites
   *[other] Ver { $count } outros convites
}
# $name made $count invite links that still work.
invite-member-links = { $count ->
    [one] { $name } tem { $count } link de convite ativo
    [many] { $name } tem { $count } de links de convite ativos
   *[other] { $name } tem { $count } links de convite ativos
}
invite-none-yet = Nenhum link ativo ainda. Crie um para começar a convidar.
invite-none-own = Você ainda não tem links próprios. Crie um para começar a convidar.
invite-links-title = Links de convite
invite-links-text = Qualquer pessoa com um link pode entrar. Revogue todos os links para voltar a ser privada.
# A link with no label. $tail is the end of its code.
invite-link-unlabelled = Convite · { $tail }
# $count is how many people joined through the link.
invite-link-joins = { $count ->
    [one] { $count } membro entrou por este link
    [many] { $count } de membros entraram por este link
   *[other] { $count } membros entraram por este link
}
invite-copy-link = Copiar link
invite-revoke-link = Revogar link
invite-creating-short = Criando…
invite-create-link = Criar link de convite
# $name is the community's name.
invite-title = Convidar para { $name }
invite-lead = Traga pessoas para a sua comunidade.
invite-direct-title = Convites diretos
invite-direct-text = Escolha contatos para convidar ou cole um npub para adicionar alguém novo.
# $count is how many contacts are picked.
invite-send = Convidar { $count }
invite-done = Concluir
