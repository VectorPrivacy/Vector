### Rols de la comunitat: la llista de rols i les pàgines d’un rol.

## Seccions

roles-section-role-list = Llista de rols
    .keys = rols rol llista ordre rang crear permisos
roles-section-everyone-permissions = Permisos
    .keys = everyone tothom rol permisos vetar expulsar gestionar
roles-section-role-display = Aspecte
    .keys = rol nom color accés canal àmbit
roles-section-role-permissions = Permisos
    .keys = rol permisos vetar expulsar gestionar
roles-section-role-members = Membres
    .keys = rol membres titulars assignar donar

## Permisos d’un rol

roles-perm-manage-community = Gestionar la comunitat
    .desc = Canviar el nom, la icona i la descripció de la comunitat.
roles-perm-manage-channels = Gestionar canals
    .desc = Crear, canviar el nom i eliminar canals.
roles-perm-manage-roles = Gestionar rols
    .desc = Crear i editar rols per sota del seu i donar-los a membres.
roles-perm-create-invites = Crear invitacions
    .desc = Fer enllaços d’invitació i convidar gent directament.
roles-perm-view-audit-log = Veure el registre d’auditoria
    .desc = Veure el registre de les accions de moderació i gestió.
roles-perm-kick = Expulsar membres
    .desc = Fer fora membres que tenen per sota. Un membre expulsat pot tornar a entrar.
roles-perm-ban = Vetar membres
    .desc = Vetar membres que tenen per sota: els silencia i els deixa fora per sempre.
roles-perm-manage-messages = Gestionar missatges
    .desc = Amagar missatges de membres que tenen per sota.
roles-perm-pin = Fixar missatges
    .desc = Fixar missatges en un canal perquè tothom els vegi.
roles-perm-manage-threads = Gestionar els fils
    .desc = Bloquejar publicacions i editar el títol i les etiquetes de qualsevol.
roles-perm-timeout = Aïllar membres temporalment
    .desc = Aïllar durant un temps membres que tenen per sota.
roles-perm-manage-nicknames = Gestionar sobrenoms
    .desc = Canviar els sobrenoms dels membres que tenen per sota.
roles-perm-view-channels = Veure canals
    .desc = Veure els canals i llegir el que s’hi publica.
roles-perm-view-channels-locks = Mentre està desactivat, els canals passen a ser privats: només els poden llegir els rols i membres que el canal permeti.
roles-perm-send = Enviar missatges
    .desc = Publicar als canals.
roles-perm-threads = Enviar als fils
    .desc = Respondre als fils.
roles-perm-attach = Adjuntar fitxers
    .desc = Compartir imatges, vídeos i fitxers.
roles-perm-react = Afegir reaccions
    .desc = Reaccionar als missatges.
roles-perm-history = Llegir l’historial de missatges
    .desc = Llegir el que es va publicar abans que poguessin veure un canal.
roles-perm-connect = Connectar
    .desc = Unir-se a trucades.
roles-perm-speak = Parlar
    .desc = Parlar a les trucades.
roles-perm-video = Vídeo
    .desc = Compartir la càmera o la pantalla a les trucades.
roles-perm-priority = Orador prioritari
    .desc = Fer-se sentir per sobre dels altres mentre parlen.
roles-perm-mute = Silenciar membres
    .desc = Silenciar membres que tenen per sota a les trucades.
roles-perm-deafen = Treure el so a membres
    .desc = Treure el so a membres que tenen per sota a les trucades.
roles-perm-move = Moure membres
    .desc = Moure membres que tenen per sota entre trucades.
roles-perm-mention-everyone = Mencionar @everyone
    .desc = Avisar tothom alhora i mencionar qualsevol rol.
roles-perm-change-nickname = Canviar el sobrenom
    .desc = Triar el nom amb què se’ls coneix en aquesta comunitat.

## Grups de permisos

roles-group-community = Comunitat
roles-group-moderation = Moderació
roles-group-channels = Canals
roles-group-voice = Veu
roles-group-chat = Xat

## La llista de rols

roles-title = Rols
roles-loading = Carregant...
roles-private-channel = un canal privat
roles-owner = Propietari
roles-none = Encara no hi ha rols. Crea’n un per començar a donar permisos als membres.
roles-unnamed = Rol sense nom
roles-held = { $count ->
    [one] { $count } membre
   *[other] { $count } membres
}
roles-held-everyone = tots els membres
roles-upgrade-title = Hi ha rols nous disponibles
roles-upgrade-text = @everyone, permisos de canals i de veu, i rols que pots eliminar. Tots els rols es mantenen, i els canals privats conserven qui els pot llegir.
roles-upgrade = Canvia
roles-create = Crea un rol
roles-lede = Els membres tenen els permisos de tots els rols que tenen. Un rol només pot gestionar els rols que té per sota, així que l’ordre importa: arrossega per ordenar.
roles-count = { $max ->
    [one] { $count } de { $max } rol
   *[other] { $count } de { $max } rols
}

## Les pàgines d’un rol

roles-back = Tots els rols
roles-everyone-lede = El que té tothom abans de qualsevol rol. Un rol hi pot afegir, mai treure.
roles-custom-colour = Color personalitzat
roles-preview-unnamed = rol nou
roles-new = Rol nou
roles-read-only = Aquest rol és igual o superior al teu, així que el pots veure però no canviar.
roles-name = Nom del rol
roles-colour = Color del rol
roles-display-separately = Mostra els membres per separat
    .desc = Llistar-ne els membres sota el nom del rol a la llista de membres.
roles-mentionable = Permet que qualsevol mencioni aquest rol
    .desc = Si no, només l’avisen els membres que poden mencionar @everyone.
roles-access = Accés
roles-access-every-channel = Tots els canals
roles-access-only = Només #{ $channel }
roles-access-hint = Un rol d’un canal privat en controla l’accés: només qui té el rol el pot llegir. Això no es pot canviar un cop creat el rol.
roles-access-scoped = Només #{ $channel }: qui té aquest rol pot llegir el canal.
roles-access-everywhere = Tots els canals.
roles-permissions-lede = Només pots activar els permisos que també tens tu.
roles-all-hold = Tothom ja té aquest rol.
roles-no-matches = Cap resultat.
roles-cancel = Cancel·la
roles-adding = Afegint...
roles-add = Afegeix
roles-add-count = Afegeix-ne { $count }
roles-nobody = Encara ningú té aquest rol.
roles-remove = Treu del rol
roles-members = Membres
roles-add-members = Afegeix membres
roles-delete = Elimina el rol

## Eliminar un rol i passar als rols nous

roles-new-name = rol nou
roles-this-role = aquest rol
roles-delete-title = Elimina el rol
roles-delete-text = { $holders ->
    [0] Eliminar { $name }? No es pot desfer.
    [one] Eliminar { $name }? El membre que el té perd els seus permisos. No es pot desfer.
   *[other] Eliminar { $name }? Els { $holders } membres que el tenen perden els seus permisos. No es pot desfer.
}
roles-switch-title = Passar als rols nous
roles-switch-text = Afegeix @everyone, permisos de canals i l’eliminació de rols. Tots els rols es mantenen. Els membres amb un Vector més antic conserven els rols d’abans del canvi i no veuran els canvis posteriors fins que actualitzin.
roles-switch = Canvia
roles-name-required = El rol ha de tenir un nom
roles-change-failed = No s’han pogut canviar els rols
roles-holders-failed = No s’ha pogut canviar qui té aquest rol
