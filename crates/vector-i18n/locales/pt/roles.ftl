### pt: machine-drafted, awaiting review by native speakers.

## Sections

roles-section-role-list = Lista de cargos
    .keys = cargos lista de cargos ordem hierarquia criar permissões roles rank
roles-section-everyone-permissions = Permissões
    .keys = todos cargo permissões banir expulsar gerir everyone role permissions ban kick
roles-section-role-display = Ecrã
    .keys = cargo nome cor acesso canal âmbito colour color display
roles-section-role-permissions = Permissões
    .keys = cargo permissões banir expulsar gerir role permissions ban kick
roles-section-role-members = Membros
    .keys = cargo membros titulares atribuir dar role members assign

## Permissions

roles-perm-manage-community = Gerir comunidade
    .desc = Alterar o nome, o ícone e a descrição da comunidade.
roles-perm-manage-channels = Gerir canais
    .desc = Criar, renomear e eliminar canais.
roles-perm-manage-roles = Gerir cargos
    .desc = Criar e editar cargos abaixo do seu e atribuí-los a membros.
roles-perm-create-invites = Criar convites
    .desc = Criar ligações de convite e convidar pessoas diretamente.
roles-perm-view-audit-log = Ver registo de auditoria
    .desc = Ver o registo das ações de moderação e gestão.
roles-perm-kick = Expulsar membros
    .desc = Remover membros abaixo do seu cargo. Um membro expulso pode voltar a entrar.
roles-perm-ban = Banir membros
    .desc = Banir membros abaixo do seu cargo: deixam de poder escrever e perdem o acesso em definitivo.
roles-perm-manage-messages = Gerir mensagens
    .desc = Ocultar mensagens de membros abaixo do seu cargo.
roles-perm-pin = Fixar mensagens
    .desc = Fixar mensagens num canal para todos verem.
roles-perm-manage-threads = Gerir tópicos
    .desc = Bloquear publicações e editar o título e as etiquetas de qualquer uma.
roles-perm-timeout = Suspender membros
    .desc = Suspender durante algum tempo membros abaixo do seu cargo.
roles-perm-manage-nicknames = Gerir alcunhas
    .desc = Alterar as alcunhas de membros abaixo do seu cargo.
roles-perm-view-channels = Ver canais
    .desc = Ver canais e ler o que é publicado neles.
roles-perm-view-channels-locks = Enquanto estiver desativado, os canais passam a ser privados: só os cargos e membros que o canal permitir os podem ler.
roles-perm-send = Enviar mensagens
    .desc = Publicar em canais.
roles-perm-threads = Enviar em tópicos
    .desc = Responder em tópicos.
roles-perm-attach = Anexar ficheiros
    .desc = Partilhar imagens, vídeos e ficheiros.
roles-perm-react = Adicionar reações
    .desc = Reagir a mensagens.
roles-perm-history = Ler histórico de mensagens
    .desc = Ler o que foi publicado antes de poderem ver um canal.
roles-perm-connect = Ligar
    .desc = Entrar em chamadas.
roles-perm-speak = Falar
    .desc = Falar em chamadas.
roles-perm-video = Vídeo
    .desc = Partilhar a câmara ou o ecrã em chamadas.
roles-perm-priority = Voz prioritária
    .desc = Ser ouvido acima dos outros enquanto fala.
roles-perm-mute = Silenciar membros
    .desc = Silenciar membros abaixo do seu cargo em chamadas.
roles-perm-deafen = Ensurdecer membros
    .desc = Ensurdecer membros abaixo do seu cargo em chamadas.
roles-perm-move = Mover membros
    .desc = Mover membros abaixo do seu cargo entre chamadas.
roles-perm-mention-everyone = Mencionar @everyone
    .desc = Notificar todos de uma vez e mencionar qualquer cargo.
roles-perm-change-nickname = Alterar alcunha
    .desc = Escolher o nome que usam nesta comunidade.

## Groups

roles-group-community = Comunidade
roles-group-moderation = Moderação
roles-group-channels = Canais
roles-group-voice = Voz
roles-group-chat = Conversas

## The role list

roles-title = Cargos
roles-loading = A carregar...
roles-private-channel = um canal privado
roles-owner = Proprietário
roles-none = Ainda não há cargos. Crie um para começar a dar permissões aos membros.
roles-unnamed = Cargo sem nome
roles-held = { $count ->
    [0] { $count } membros
    [one] { $count } membro
    [many] { $count } de membros
   *[other] { $count } membros
}
roles-held-everyone = todos os membros
roles-upgrade-title = Há novos cargos disponíveis
roles-upgrade-text = @everyone, permissões de canais e de voz, e cargos que pode eliminar. Todos os cargos são mantidos, e os canais privados mantêm quem os pode ler.
roles-upgrade = Mudar
roles-create = Criar cargo
roles-lede = Os membros recebem as permissões de todos os cargos que têm. Um cargo só pode gerir os cargos abaixo dele, por isso a ordem importa: arraste para organizar.
roles-count = { $max ->
    [one] { $count } de { $max } cargo
    [many] { $count } de { $max } de cargos
   *[other] { $count } de { $max } cargos
}

## One role's pages

roles-back = Todos os cargos
roles-everyone-lede = O que todos os membros têm antes de qualquer cargo. Um cargo pode acrescentar, nunca retirar.
roles-custom-colour = Cor personalizada
roles-preview-unnamed = novo cargo
roles-new = Novo cargo
roles-read-only = Este cargo está ao nível do seu ou acima, pelo que o pode ver mas não alterar.
roles-name = Nome do cargo
roles-colour = Cor do cargo
roles-display-separately = Mostrar membros em separado
    .desc = Listar os seus membros sob o nome do cargo na lista de membros.
roles-mentionable = Permitir que qualquer pessoa mencione este cargo
    .desc = Caso contrário, só os membros que podem mencionar @everyone o notificam.
roles-access = Acesso
roles-access-every-channel = Todos os canais
roles-access-only = Apenas #{ $channel }
roles-access-hint = Um cargo de um canal privado controla o acesso a esse canal: só quem tem o cargo o pode ler. Isto não pode ser alterado depois de o cargo ser criado.
roles-access-scoped = Apenas #{ $channel }: quem tem este cargo pode ler o canal.
roles-access-everywhere = Todos os canais.
roles-permissions-lede = Só pode ativar permissões que também tenha.
roles-all-hold = Todos já têm este cargo.
roles-no-matches = Sem resultados.
roles-cancel = Cancelar
roles-adding = A adicionar...
roles-add = Adicionar
roles-add-count = Adicionar { $count }
roles-nobody = Ninguém tem este cargo ainda.
roles-remove = Remover do cargo
roles-members = Membros
roles-add-members = Adicionar membros
roles-delete = Eliminar cargo

## Deleting a role

roles-new-name = novo cargo
roles-this-role = este cargo
roles-delete-title = Eliminar cargo
roles-delete-text = { $holders ->
    [0] Eliminar { $name }? Isto não pode ser anulado.
    [one] Eliminar { $name }? O membro que o tem perde as suas permissões. Isto não pode ser anulado.
   *[other] Eliminar { $name }? Os { $holders } membros que o têm perdem as suas permissões. Isto não pode ser anulado.
}
roles-switch-title = Mudar para os novos cargos
roles-switch-text = Acrescenta @everyone, permissões de canais e eliminação de cargos. Todos os cargos são mantidos. Os membros com uma versão mais antiga do Vector mantêm os cargos anteriores à mudança e não verão alterações posteriores até atualizarem.
roles-switch = Mudar
roles-name-required = Um cargo precisa de um nome
roles-change-failed = Não foi possível alterar os cargos
roles-holders-failed = Não foi possível alterar quem tem este cargo
