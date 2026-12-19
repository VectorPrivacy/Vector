### pt-BR: machine-drafted, awaiting review by native speakers.

## The steps along the top

create-community-step-name = Nome
create-community-step-access = Acesso
create-community-step-invite = Convite

## Each step's title and lead line

create-community-name-title = Dê um nome à sua comunidade
    .lead = Escolha um nome e, se quiser, um ícone. Você pode mudar os dois depois.
create-community-access-title = Quem pode entrar?
    .lead = Você pode mudar isso depois em Convidar Pessoas.
# The last step of a public community: it has a link to share.
create-community-share-title = Compartilhe seu link de convite
    .lead = Sua comunidade está no ar. Envie este link onde sua galera estiver.
# The last step of a private community: picking people to invite.
create-community-invite-title = Convide seus amigos
    .lead = Só quem você convidar pode entrar. Escolha algumas pessoas agora ou convide depois.

## The form

create-community-icon = Escolher ícone da comunidade
create-community-private = Privada
    .desc = Só os membros podem convidar outras pessoas.
create-community-public = Pública
    .desc = Qualquer pessoa com um link de convite pode entrar. Você receberá um para compartilhar na hora.

## A public community's invite link. Headings are shown in capitals.

create-community-link = Link de Convite
create-community-link-enlarge = Ampliar QR code
# $error says what went wrong.
create-community-link-failed = Não foi possível criar o link. { $error }
create-community-link-preparing = Preparando
create-community-link-retry = Tentar de Novo
create-community-link-copy = Copiar Link
create-community-link-copied = Copiado
create-community-link-qr = Mostrar QR
create-community-link-note = Você pode criar mais links, ou desativar este, a qualquer momento em Convidar Pessoas.

## Buttons

create-community-next = Avançar
create-community-back = Voltar
create-community-create = Criar Comunidade
create-community-open = Abrir Comunidade
# $count is how many people are picked; with none, the button reads create-community-invite-none.
create-community-invite = Convidar { $count }
create-community-invite-none = Convidar
create-community-skip = Pular por enquanto

## While it's made

create-community-name-placeholder = Nome da Comunidade
create-community-friends-search = Busque amigos ou cole um npub
create-community-link-making = Criando seu link
create-community-link-ready = Link de convite pronto em Convidar Pessoas
create-community-stage-creating = Criando sua comunidade
create-community-stage-online = Colocando no ar
create-community-stage-owner = Tornando você o dono
create-community-stage-done = Quase pronto
create-community-failed = Falha ao criar a comunidade
create-community-avatar-failed = Comunidade criada, mas o envio do avatar falhou
# $done is which invite is going out and $total how many there are.
create-community-inviting = Convidando { $done } de { $total }
create-community-invites-failed = Falha nos convites
create-community-invites-sent = Convites enviados
# $count is how many invites didn't go out.
create-community-invites-some-failed = { $count ->
    [one] { $count } convite não pôde ser enviado
    [many] { $count } de convites não puderam ser enviados
   *[other] { $count } convites não puderam ser enviados
}
