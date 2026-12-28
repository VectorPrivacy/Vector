### pt: machine-drafted, awaiting review by native speakers.

community-hide-banner = Ocultar banner
community-show-banner = Mostrar banner

## The community's menu

community-invite = Convidar pessoas
community-nickname = Alterar alcunha
community-settings = Definições da comunidade
community-moderation = Moderação
community-flagged = { $count } sinalizados
community-delete = Eliminar comunidade
community-leave = Sair da comunidade

## A channel's or category's menu

channel-menu-delete = Eliminar canal
channel-menu-edit-category = Editar categoria
channel-menu-delete-category = Eliminar categoria

## Leaving or deleting a community

community-delete-title = Eliminar esta comunidade?
community-delete-text = Isto acaba de vez com “<b>{ $name }</b>” para todos, incluindo para si. Não podem ser enviadas novas mensagens e ninguém pode voltar a entrar. As pessoas ainda podem eliminar as suas mensagens anteriores. Esta ação não pode ser anulada.<br><br>Escreva o nome da comunidade para confirmar:
community-leave-text = Sair de “<b>{ $name }</b>”? Vai precisar de um novo convite para voltar a entrar.

## A member posting without a membership on record

community-departed-title = Membro que saiu
community-departed-text = Saiu ou foi removido, mas continua a publicar. Isto pode ser suspeito, fique atento.
community-unannounced-title = Membro não anunciado
community-unannounced-text = Entrou e publica sem nunca ter publicado um evento de entrada. Isto pode ser suspeito, fique atento.

community-private-channel = canal privado
community-name-placeholder = Nome da comunidade
community-description-placeholder = Diga às pessoas o que as traz aqui

## Setting a nickname in a community

community-nickname-title = Alterar alcunha
community-nickname-title-other = Alterar a alcunha de { $name }
community-nickname-placeholder = Alcunha
community-nickname-text-mine = Todos nesta comunidade a veem. Deixe vazio para usar o seu próprio nome.
community-nickname-text-theirs = Todos nesta comunidade a veem. Deixe vazio para usar o nome da própria pessoa.
community-nickname-failed = Não foi possível definir a alcunha

## Joining

community-invalid-invite = Convite inválido
community-invalid-invite-text = Não foi possível carregar esta ligação de convite.
community-invalid-invite-why = Não foi possível carregar esta ligação de convite.

    { $error }
community-invite-loading = A carregar o convite da comunidade…
community-join-title = Entrar em { $name }?
community-join-text = Recebeu um convite para entrar em { $name }.
community-joining = A entrar em { $name }…
community-join-failed = Falha ao entrar
community-join-refused = Não foi possível entrar
community-removed-by-admin = Um administrador retirou-lhe o acesso a esta comunidade
community-move-failed = Não foi possível movê-lo

## Opening a go link

go-broken = Essa ligação está danificada
go-not-member = Não está nesta comunidade
go-channel-unavailable = Esse canal não está disponível para si
go-message-deleted = Essa mensagem foi eliminada
go-message-not-yet = Essa mensagem ainda não está neste dispositivo
go-message-missing = Essa mensagem não está neste dispositivo

## A channel row's buttons, and the header's

community-channel-invite = Convidar pessoas
community-channel-edit = Editar canal
community-channel-chat = Abrir conversa
community-add-channel-to = Adicionar um canal a { $category }
community-chat-options = Opções da conversa
community-details-hide = Ocultar detalhes
community-details-show = Mostrar detalhes
community-member-count = { $count ->
    [0] { $count } membros
    [one] { $count } membro
    [many] { $count } de membros
   *[other] { $count } membros
}

## Unread hints

community-unread-messages = Mensagens não lidas
community-unread-mentions = Menções não lidas

community-no-access-title = Ainda sem acesso
community-no-access-text = Ainda não consegues ver nenhum canal aqui. Vão aparecer quando receberes uma função que os abra.
community-keys-wait-title = A desbloquear os teus canais
community-keys-wait-text = Deixaram-te entrar. Os canais aparecem quando as chaves chegarem a este dispositivo.
community-no-channels-title = Ainda não há canais
community-no-channels-wait = Esta comunidade não tem canais. Aparecem aqui quando alguém adicionar um.
community-no-channels-create = Cria o primeiro canal, para as pessoas terem onde conversar.

## The member list

community-section-admin = Administradores
community-section-members = Membros
community-owner = Proprietário
community-bot = Bot
community-departed = Publica depois de sair
community-unannounced = Nunca anunciou a entrada
community-members-loading = A carregar membros…
community-members-quiet = Ninguém falou ainda. Os membros aparecem aqui depois de publicarem.
community-members-no-matches = Sem resultados.

## An invite to a community

community-invite-card = Convite para comunidade
community-invite-accept = Aceitar convite
community-invite-decline = Recusar convite
community-invite-from = De
community-invite-owner = Proprietário
community-invite-sent = Enviado
community-invite-received = Recebido
community-invite-expires = Expira
community-invite-accept-short = Aceitar
community-invite-decline-short = Recusar

## Why a community step failed

community-not-found = Comunidade não encontrada
community-unknown-channel = Canal de comunidade desconhecido
community-channel-not-found = Canal não encontrado na comunidade
community-channel-needs-name = Um canal precisa de um nome
community-no-relays = Nenhum relay disponível para alojar a comunidade
community-no-media-servers = Nenhum servidor Blossom configurado.
community-first-channel = O primeiro canal da comunidade não pode ser eliminado
community-empty-attachment = Anexo vazio
community-signer-unavailable = Assinador indisponível: { $error }
community-upload-failed = Falha no envio: { $error }
