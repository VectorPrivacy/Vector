### gl: machine-drafted, awaiting review by native speakers.

roles-section-role-list = Lista de roles
    .keys = roles rol lista orde ordenar rango crear permisos

roles-section-everyone-permissions = Permisos
    .keys = everyone todos rol permisos vetar expulsar xestionar

roles-section-role-display = Aparencia
    .keys = rol nome cor acceso canle ámbito

roles-section-role-permissions = Permisos
    .keys = rol permisos vetar expulsar xestionar

roles-section-role-members = Membros
    .keys = rol membros asignar dar quitar

roles-perm-manage-community = Xestionar a comunidade
    .desc = Cambiar o nome, a icona e a descrición da comunidade.

roles-perm-manage-channels = Xestionar canles
    .desc = Crear, renomear e eliminar canles.

roles-perm-manage-roles = Xestionar roles
    .desc = Crear e editar roles por debaixo do seu e darllos aos membros.

roles-perm-create-invites = Crear convites
    .desc = Crear ligazóns de convite e convidar xente directamente.

roles-perm-view-audit-log = Ver o rexistro de auditoría
    .desc = Consultar o rexistro das accións de moderación e xestión.

roles-perm-kick = Expulsar membros
    .desc = Botar da comunidade a membros por debaixo do seu rol. Despois poden volver entrar.

roles-perm-ban = Vetar membros
    .desc = Vetar a membros por debaixo do seu rol: non poderán escribir nin volver entrar.

roles-perm-manage-messages = Xestionar mensaxes
    .desc = Ocultar mensaxes de membros por debaixo do seu rol.

roles-perm-pin = Fixar mensaxes
    .desc = Fixar mensaxes nunha canle para que as vexa todo o mundo.

roles-perm-manage-threads = Xestionar fíos
    .desc = Bloquear publicacións e editar o título e as etiquetas de calquera delas.

roles-perm-timeout = Silenciar membros temporalmente
    .desc = Impedir que escriban durante un tempo os membros por debaixo do seu rol.

roles-perm-manage-nicknames = Xestionar alcumes
    .desc = Cambiar o alcume de membros por debaixo do seu rol.

roles-perm-view-channels = Ver canles
    .desc = Ver as canles e ler o que se publica nelas.
roles-perm-view-channels-locks = Mentres estea desactivado, as canles pasan a ser privadas: só poden lelas os roles e membros que cada canle permita.

roles-perm-send = Enviar mensaxes
    .desc = Escribir nas canles.

roles-perm-threads = Escribir en fíos
    .desc = Responder nos fíos.

roles-perm-attach = Anexar ficheiros
    .desc = Compartir imaxes, vídeos e ficheiros.

roles-perm-react = Engadir reaccións
    .desc = Reaccionar ás mensaxes.

roles-perm-history = Ler o historial de mensaxes
    .desc = Ler o que se publicou antes de ter acceso á canle.

roles-perm-connect = Conectarse
    .desc = Entrar nas chamadas.

roles-perm-speak = Falar
    .desc = Falar nas chamadas.

roles-perm-video = Vídeo
    .desc = Compartir a cámara ou a pantalla nas chamadas.

roles-perm-priority = Prioridade ao falar
    .desc = Facer que a súa voz se oia por riba das demais cando fala.

roles-perm-mute = Silenciar membros
    .desc = Silenciar nas chamadas a membros por debaixo do seu rol.

roles-perm-deafen = Enxordecer membros
    .desc = Quitarlles o son nas chamadas aos membros por debaixo do seu rol.

roles-perm-move = Mover membros
    .desc = Mover a membros por debaixo do seu rol dunha chamada a outra.

roles-perm-mention-everyone = Mencionar @everyone
    .desc = Avisar a todo o mundo á vez e mencionar calquera rol.

roles-perm-change-nickname = Cambiar alcume
    .desc = Escoller o nome que quere usar nesta comunidade.

roles-group-community = Comunidade

roles-group-moderation = Moderación

roles-group-channels = Canles

roles-group-voice = Voz

roles-group-chat = Conversa

roles-title = Roles

roles-loading = Cargando…

roles-private-channel = unha canle privada

roles-owner = Propiedade

roles-none = Aínda non hai roles. Crea un para empezar a darlles permisos aos membros.

roles-unnamed = Rol sen nome

roles-held = { $count ->
    [one] { $count } membro
   *[other] { $count } membros
}

roles-held-everyone = todos os membros

roles-upgrade-title = Hai un novo sistema de roles

roles-upgrade-text = @everyone, permisos de canle e de voz, e roles que se poden eliminar. Consérvanse todos os roles, e as canles privadas seguen visibles para a mesma xente.

roles-upgrade = Cambiar

roles-create = Crear rol

roles-lede = Cada membro ten os permisos de todos os seus roles. Un rol só pode xestionar os que ten por debaixo, así que a orde importa: arrastra para ordenalos.

roles-count = { $max ->
    [one] { $count } de { $max } rol
   *[other] { $count } de { $max } roles
}

roles-back = Todos os roles

roles-everyone-lede = O que pode facer calquera membro, aínda que non teña ningún rol. Un rol pode engadir permisos, pero nunca quitar estes.

roles-custom-colour = Cor personalizada

roles-preview-unnamed = novo rol

roles-new = Novo rol

roles-read-only = Este rol está á altura do teu ou por riba, así que podes velo pero non cambialo.

roles-name = Nome do rol

roles-colour = Cor do rol

roles-display-separately = Mostrar os membros á parte
    .desc = Agrupa os seus membros baixo o nome do rol na lista de membros.

roles-mentionable = Permitir que calquera mencione este rol
    .desc = Se non, só poden avisalo os membros que poden mencionar @everyone.

roles-access = Acceso

roles-access-every-channel = Todas as canles

roles-access-only = Só #{ $channel }

roles-access-hint = Un rol limitado a unha canle privada é a súa lista de acceso: só pode ler nela quen o teña. Isto non se pode cambiar despois de crear o rol.

roles-access-scoped = Só #{ $channel }. Para ler nesa canle hai que ter este rol.

roles-access-everywhere = Todas as canles.

roles-permissions-lede = Só podes activar permisos que ti tamén teñas.

roles-all-hold = Todos os membros teñen xa este rol.

roles-no-matches = Non hai coincidencias.

roles-cancel = Cancelar

roles-adding = Engadindo…

roles-add = Engadir

roles-add-count = Engadir { $count }

roles-nobody = Aínda non ten ninguén este rol.

roles-remove = Quitar do rol

roles-members = Membros

roles-add-members = Engadir membros

roles-delete = Eliminar rol

roles-new-name = novo rol

roles-this-role = este rol

roles-delete-title = Eliminar rol

roles-delete-text = { $holders ->
    [0] Eliminar { $name }? Isto non se pode desfacer.
    [one] Eliminar { $name }? O membro que o ten perderá os seus permisos. Isto non se pode desfacer.
   *[other] Eliminar { $name }? Os { $holders } membros que o teñen perderán os seus permisos. Isto non se pode desfacer.
}

roles-switch-title = Cambiar aos novos roles

roles-switch-text = Engade @everyone, permisos por canle e a opción de eliminar roles. Consérvanse todos os roles. Quen teña un Vector máis antigo seguirá cos roles de antes do cambio e non verá as novidades ata que actualice.

roles-switch = Cambiar

roles-name-required = O rol ten que ter un nome

roles-change-failed = Non se puideron cambiar os roles

roles-holders-failed = Non se puido cambiar quen ten este rol
