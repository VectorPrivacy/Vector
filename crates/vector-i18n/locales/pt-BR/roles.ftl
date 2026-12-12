### pt-BR: machine-drafted, awaiting review by native speakers.

## Sections. Each section's .keys are the words a search finds it by, separated by spaces.

roles-section-role-list = Lista de Cargos
    .keys = cargos cargo lista ordem hierarquia criar permissões permissoes funções
roles-section-everyone-permissions = Permissões
    .keys = todos everyone cargo permissões permissoes banir expulsar gerenciar
roles-section-role-display = Exibição
    .keys = cargo nome cor acesso canal escopo
roles-section-role-permissions = Permissões
    .keys = cargo permissões permissoes banir expulsar gerenciar
roles-section-role-members = Membros
    .keys = cargo membros titulares atribuir dar

## Permissions a role can hold. Each has a name and, in .desc, what it allows.

roles-perm-manage-community = Gerenciar Comunidade
    .desc = Alterar o nome, o ícone e a descrição da comunidade.
roles-perm-manage-channels = Gerenciar Canais
    .desc = Criar, renomear e excluir canais.
roles-perm-manage-roles = Gerenciar Cargos
    .desc = Criar e editar cargos abaixo do seu e dá-los aos membros.
roles-perm-create-invites = Criar Convites
    .desc = Criar links de convite e convidar pessoas diretamente.
roles-perm-view-audit-log = Ver Registro de Auditoria
    .desc = Ver o registro das ações de moderação e gerenciamento.
roles-perm-kick = Expulsar Membros
    .desc = Remover membros abaixo do seu cargo. Um membro expulso pode voltar.
roles-perm-ban = Banir Membros
    .desc = Banir membros abaixo do seu cargo, silenciando-os e cortando o acesso de vez.
roles-perm-manage-messages = Gerenciar Mensagens
    .desc = Ocultar mensagens de membros abaixo do seu cargo.
roles-perm-pin = Fixar Mensagens
    .desc = Fixar mensagens em um canal para todos verem.
roles-perm-timeout = Castigar Membros
    .desc = Colocar de castigo membros abaixo do seu cargo, impedindo-os de participar por um tempo.
roles-perm-manage-nicknames = Gerenciar Apelidos
    .desc = Alterar os apelidos de membros abaixo do seu cargo.
roles-perm-view-channels = Ver Canais
    .desc = Ver os canais e ler o que é postado neles.
roles-perm-send = Enviar Mensagens
    .desc = Postar nos canais.
roles-perm-threads = Enviar em Tópicos
    .desc = Responder em tópicos.
roles-perm-attach = Anexar Arquivos
    .desc = Compartilhar imagens, vídeos e arquivos.
roles-perm-react = Adicionar Reações
    .desc = Reagir às mensagens.
roles-perm-history = Ler Histórico de Mensagens
    .desc = Ler o que foi postado antes de poder ver um canal.
roles-perm-connect = Conectar
    .desc = Entrar em chamadas.
roles-perm-speak = Falar
    .desc = Falar nas chamadas.
roles-perm-video = Vídeo
    .desc = Compartilhar a câmera ou a tela nas chamadas.
roles-perm-priority = Voz Prioritária
    .desc = Ter a voz ouvida acima das demais enquanto fala.
roles-perm-mute = Silenciar Membros
    .desc = Silenciar o microfone de membros abaixo do seu cargo nas chamadas.
roles-perm-deafen = Ensurdecer Membros
    .desc = Desativar o áudio de membros abaixo do seu cargo nas chamadas.
roles-perm-move = Mover Membros
    .desc = Mover membros abaixo do seu cargo entre chamadas.
roles-perm-mention-everyone = Mencionar @everyone
    .desc = Notificar todo mundo de uma vez e mencionar qualquer cargo.
roles-perm-change-nickname = Alterar Apelido
    .desc = Escolher o seu apelido nesta comunidade.

## The groups the permissions are listed under

roles-group-community = Comunidade
roles-group-moderation = Moderação
roles-group-channels = Canais
roles-group-voice = Voz
roles-group-chat = Chat

## The role list

roles-title = Cargos
roles-loading = Carregando...
# Stands in for a channel whose name isn't known
roles-private-channel = um canal privado
# Marks the community's owner at the top of the role list
roles-owner = Dono
roles-none = Ainda não há cargos. Crie um para começar a dar permissões aos membros.
roles-unnamed = Cargo sem nome
# $count is how many members hold the role.
roles-held = { $count ->
    [one] { $count } membro
    [many] { $count } de membros
   *[other] { $count } membros
}
# Beside @everyone, in place of a count
roles-held-everyone = todos os membros
roles-upgrade-title = Há novos cargos disponíveis
roles-upgrade-text = @everyone, permissões de canal e de voz, e cargos que você pode excluir. Todos os cargos são mantidos, e os canais privados mantêm quem pode lê-los.
roles-upgrade = Mudar
roles-create = Criar Cargo
roles-lede = Os membros recebem as permissões de todos os cargos que têm. Um cargo só pode gerenciar os cargos abaixo dele, então a ordem importa: arraste para organizar.
# $count is how many roles the community has, $max the most it can.
roles-count = { $max ->
    [one] { $count } de { $max } cargo
    [many] { $count } de { $max } de cargos
   *[other] { $count } de { $max } cargos
}

## One role's pages

roles-back = Todos os Cargos
roles-everyone-lede = O que todo membro tem antes de qualquer cargo. Um cargo pode acrescentar a isso, nunca tirar.
roles-custom-colour = Cor personalizada
# The preview of a role that has no name yet
roles-preview-unnamed = novo cargo
roles-new = Novo Cargo
roles-read-only = Este cargo está no mesmo nível ou acima do seu, então você pode vê-lo, mas não alterá-lo.
roles-name = Nome do Cargo
roles-colour = Cor do Cargo
roles-display-separately = Mostrar membros separadamente
    .desc = Listar os membros desse cargo sob o nome dele na lista de membros.
roles-mentionable = Permitir que qualquer pessoa mencione este cargo
    .desc = Caso contrário, só os membros que podem mencionar @everyone o notificam.
roles-access = Acesso
roles-access-every-channel = Todos os canais
# A choice scoping a new role to one private channel. $channel is its name, after its # sign.
roles-access-only = Somente #{ $channel }
roles-access-hint = Um cargo restrito a um canal privado é a lista de acesso desse canal: ter o cargo é o que permite alguém ler lá. Isso não pode ser alterado depois que o cargo existe.
# $channel is the private channel's name, after its # sign.
roles-access-scoped = Somente #{ $channel }. Ter este cargo é o que permite alguém ler esse canal.
roles-access-everywhere = Todos os canais.
roles-permissions-lede = Você só pode ativar permissões que você mesmo tem.
roles-all-hold = Todos já têm este cargo.
roles-no-matches = Nenhum resultado.
roles-cancel = Cancelar
roles-adding = Adicionando...
roles-add = Adicionar
# $count is how many picked members the button adds.
roles-add-count = Adicionar { $count }
roles-nobody = Ninguém tem este cargo ainda.
roles-remove = Remover do cargo
roles-members = Membros
roles-add-members = Adicionar Membros
roles-delete = Excluir Cargo

## Deleting a role, and switching a community to the new roles

# A new role's name until it's given one.
roles-new-name = novo cargo
# Stands in for a role with no name in roles-delete-text.
roles-this-role = este cargo
roles-delete-title = Excluir cargo
# $name is the role's name; $holders is how many members hold it.
roles-delete-text = { $holders ->
    [0] Excluir { $name }? Isso não pode ser desfeito.
    [one] Excluir { $name }? O membro que o tem perde as permissões dele. Isso não pode ser desfeito.
   *[other] Excluir { $name }? Os { $holders } membros que o têm perdem as permissões dele. Isso não pode ser desfeito.
}
roles-switch-title = Mudar para os novos cargos
roles-switch-text = Adiciona @everyone, permissões de canal e exclusão de cargos. Todos os cargos são mantidos. Membros em um Vector mais antigo mantêm os cargos de antes da mudança e não verão as alterações seguintes até atualizarem.
roles-switch = Mudar
roles-name-required = Um cargo precisa de um nome
roles-change-failed = Não foi possível alterar os cargos
roles-holders-failed = Não foi possível alterar quem tem este cargo
