### pt-BR: machine-drafted, awaiting review by native speakers.

community-hide-banner = Ocultar banner
community-show-banner = Mostrar banner

## The community's menu

community-invite = Convidar pessoas
community-nickname = Alterar apelido
community-settings = Configurações da comunidade
community-moderation = Moderação
# Beside Moderation during a raid. $count is how many members are flagged.
community-flagged = { $count } sinalizados
community-delete = Excluir comunidade
community-leave = Sair da comunidade

## A channel's or category's menu

channel-menu-delete = Excluir canal
channel-menu-edit-category = Editar categoria
channel-menu-delete-category = Excluir categoria

## Leaving or deleting a community

community-delete-title = Excluir esta comunidade?
# <b> is bold, <br> a line break. $name is the community's name.
community-delete-text = Isto encerra "<b>{ $name }</b>" permanentemente para todos, inclusive você. Nenhuma nova mensagem poderá ser enviada e ninguém poderá entrar de novo. As pessoas ainda podem excluir as próprias mensagens antigas. Isso não pode ser desfeito.<br><br>Digite o nome da comunidade para confirmar:
# <b> is bold. $name is the community's name.
community-leave-text = Sair de "<b>{ $name }</b>"? Você precisará de um novo convite para entrar de novo.

## A member posting without a membership on record, on clicking their mark

community-departed-title = Membro que saiu
community-departed-text = Essa pessoa saiu ou foi removida, mas continua postando. Isso pode ser suspeito, fique de olho.
community-unannounced-title = Membro sem aviso
community-unannounced-text = Essa pessoa entrou e está postando sem nunca ter publicado um evento de entrada. Isso pode ser suspeito, fique de olho.

# A private channel whose name this device can't read.
community-private-channel = Canal privado
# The community name field's and description field's placeholders.
community-name-placeholder = Nome da comunidade
community-description-placeholder = Conte o que reúne todo mundo aqui

## Setting a nickname in a community

community-nickname-title = Alterar apelido
# $name is the member's name.
community-nickname-title-other = Alterar o apelido de { $name }
community-nickname-placeholder = Apelido
community-nickname-text-mine = Todos nesta comunidade o veem. Deixe vazio para usar seu próprio nome.
community-nickname-text-theirs = Todos nesta comunidade o veem. Deixe vazio para usar o próprio nome da pessoa.
community-nickname-failed = Não foi possível definir o apelido

## Joining

community-invalid-invite = Convite inválido
community-invalid-invite-text = Não foi possível carregar este link de convite.
# $error is why, as the relays gave it.
community-invalid-invite-why = Não foi possível carregar este link de convite.

    { $error }
community-invite-loading = Carregando convite da comunidade…
# $name is the community's name.
community-join-title = Entrar em { $name }?
# $name is the community's name.
community-join-text = Você recebeu um convite para entrar em { $name }.
# $name is the community's name.
community-joining = Entrando em { $name }…
community-join-failed = Falha ao entrar
community-join-refused = Não foi possível entrar
community-removed-by-admin = Um admin removeu você desta comunidade
community-move-failed = Não foi possível movê-la

## Opening a go link

go-broken = Esse link está quebrado
go-not-member = Você não faz parte desta comunidade
go-channel-unavailable = Esse canal não está disponível para você
go-message-deleted = Essa mensagem foi excluída
go-message-not-yet = Essa mensagem ainda não está neste dispositivo
go-message-missing = Essa mensagem não está neste dispositivo

## A channel row's buttons, and the header's

community-channel-invite = Convidar pessoas
community-channel-edit = Editar canal
community-channel-chat = Abrir conversa
# $category is the category's name.
community-add-channel-to = Adicionar um canal em { $category }
community-chat-options = Opções da conversa
community-details-hide = Ocultar detalhes
community-details-show = Mostrar detalhes
# $count is how many members the community has.
community-member-count = { $count ->
    [one] { $count } membro
    [many] { $count } de membros
   *[other] { $count } membros
}

## A quiet hint at the top or bottom edge of the channel list: unread channels are scrolled
## out of view (or inside a folded category) that way. Tapping it scrolls to the next one.

community-unread-messages = Mensagens não lidas
# Shown instead when one of those channels mentions you.
community-unread-mentions = Menções não lidas

community-no-access-title = Ainda sem acesso
community-no-access-text = Você ainda não vê nenhum canal aqui. Eles vão aparecer quando você receber um cargo que os libere.
community-keys-wait-title = Desbloqueando seus canais
community-keys-wait-text = Você foi liberado para entrar. Os canais aparecem quando as chaves chegarem a este aparelho.
community-no-channels-title = Ainda não há canais
community-no-channels-wait = Esta comunidade não tem canais. Eles aparecem aqui quando alguém adicionar um.
community-no-channels-create = Crie o primeiro canal para o pessoal ter onde conversar.

## The member list. Section headings are shown in capitals.

community-section-admin = Admin
community-section-members = Membros
community-owner = Dono
community-bot = Bot
community-departed = Postando após sair
community-unannounced = Nunca anunciou a entrada
community-members-loading = Carregando membros…
community-members-quiet = Ninguém falou ainda. Os membros aparecem aqui quando postarem.
community-members-no-matches = Nenhum resultado.

## An invite to a community

community-invite-card = Convite para comunidade
community-invite-accept = Aceitar convite
community-invite-decline = Recusar convite
community-invite-from = De
community-invite-owner = Dono
community-invite-sent = Enviado
community-invite-received = Recebido
community-invite-expires = Expira
community-invite-accept-short = Aceitar
community-invite-decline-short = Recusar

## Why a community step failed

community-not-found = Comunidade não encontrada
community-unknown-channel = Canal da comunidade desconhecido
community-channel-not-found = Canal não encontrado na Comunidade
community-channel-needs-name = Um canal precisa de um nome
community-no-relays = Nenhum relay disponível para hospedar a Comunidade
community-no-media-servers = Nenhum servidor Blossom configurado.
community-first-channel = O primeiro canal da comunidade não pode ser excluído
community-empty-attachment = Anexo vazio
# $error is why.
community-signer-unavailable = Assinador indisponível: { $error }
# $error is why.
community-upload-failed = Falha no envio: { $error }
