### tl: machine-drafted, awaiting review by native speakers.

## Sections

roles-section-role-list = Listahan ng Role
    .keys = role mga role listahan ayos ranggo rank gumawa permiso permissions roles role list order create
roles-section-everyone-permissions = Mga Permiso
    .keys = lahat everyone role permiso ban kick pamahalaan permissions manage
roles-section-role-display = Display
    .keys = role pangalan kulay access channel saklaw name colour color scope
roles-section-role-permissions = Mga Permiso
    .keys = role permiso ban kick pamahalaan permissions manage
roles-section-role-members = Mga Miyembro
    .keys = role miyembro may hawak magtalaga magbigay members holders assign give

## Permissions a role can hold

roles-perm-manage-community = Pamahalaan ang Komunidad
    .desc = Palitan ang pangalan, icon at paglalarawan ng komunidad.
roles-perm-manage-channels = Pamahalaan ang mga Channel
    .desc = Gumawa, magpalit ng pangalan at magbura ng mga channel.
roles-perm-manage-roles = Pamahalaan ang mga Role
    .desc = Gumawa at mag-edit ng mga role na mas mababa sa kanila, at ibigay ang mga ito sa mga miyembro.
roles-perm-create-invites = Gumawa ng mga Imbitasyon
    .desc = Gumawa ng mga invite link at mag-imbita ng mga tao nang direkta.
roles-perm-view-audit-log = Tingnan ang Audit Log
    .desc = Makita ang tala ng mga aksyon sa moderation at pamamahala.
roles-perm-kick = I-kick ang mga Miyembro
    .desc = Alisin ang mga miyembrong mas mababa sa kanila. Puwedeng sumali ulit ang na-kick.
roles-perm-ban = I-ban ang mga Miyembro
    .desc = I-ban ang mga miyembrong mas mababa sa kanila, pinatatahimik sila at inaalis nang tuluyan.
roles-perm-manage-messages = Pamahalaan ang mga Mensahe
    .desc = Itago ang mga mensahe ng mga miyembrong mas mababa sa kanila.
roles-perm-pin = I-pin ang mga Mensahe
    .desc = Mag-pin ng mga mensahe sa channel para makita ng lahat.
roles-perm-manage-threads = Pamahalaan ang mga thread
    .desc = Mag-lock ng post, at i-edit ang title at tag ng kahit anong post.
roles-perm-timeout = I-timeout ang mga Miyembro
    .desc = Patahimikin saglit ang mga miyembrong mas mababa sa kanila.
roles-perm-manage-nicknames = Pamahalaan ang mga Palayaw
    .desc = Palitan ang palayaw ng mga miyembrong mas mababa sa kanila.
roles-perm-view-channels = Tingnan ang mga Channel
    .desc = Makita ang mga channel at mabasa ang mga naka-post doon.
roles-perm-view-channels-locks = Habang naka-off, nagiging pribado ang mga channel: ang mga role at miyembrong pinapayagan ng channel lang ang makakabasa.
roles-perm-send = Magpadala ng mga Mensahe
    .desc = Mag-post sa mga channel.
roles-perm-threads = Magpadala sa mga Thread
    .desc = Sumagot sa mga thread.
roles-perm-attach = Mag-attach ng mga File
    .desc = Magbahagi ng mga larawan, video at file.
roles-perm-react = Magdagdag ng mga Reaksyon
    .desc = Mag-react sa mga mensahe.
roles-perm-history = Basahin ang Kasaysayan ng Mensahe
    .desc = Basahin ang mga na-post bago nila nakita ang channel.
roles-perm-connect = Kumonekta
    .desc = Sumali sa mga tawag.
roles-perm-speak = Magsalita
    .desc = Makipag-usap sa mga tawag.
roles-perm-video = Video
    .desc = Ibahagi ang camera o screen nila sa mga tawag.
roles-perm-priority = Priority Speaker
    .desc = Marinig nang higit sa iba habang nagsasalita.
roles-perm-mute = I-mute ang mga Miyembro
    .desc = I-mute ang mga miyembrong mas mababa sa kanila sa mga tawag.
roles-perm-deafen = I-deafen ang mga Miyembro
    .desc = Patayin ang pandinig ng mga miyembrong mas mababa sa kanila sa mga tawag.
roles-perm-move = Ilipat ang mga Miyembro
    .desc = Ilipat ang mga miyembrong mas mababa sa kanila sa pagitan ng mga tawag.
roles-perm-mention-everyone = I-mention ang @everyone
    .desc = Abisuhan ang lahat nang sabay, at i-mention ang anumang role.
roles-perm-change-nickname = Palitan ang Palayaw
    .desc = Piliin kung ano ang itatawag sa kanila sa komunidad na ito.

## The groups the permissions are listed under

roles-group-community = Komunidad
roles-group-moderation = Moderation
roles-group-channels = Mga Channel
roles-group-voice = Voice
roles-group-chat = Chat

## The role list

roles-title = Mga Role
roles-loading = Naglo-load...
roles-private-channel = isang pribadong channel
roles-owner = Owner
roles-none = Wala pang role. Gumawa ng isa para magsimulang magbigay ng permiso sa mga miyembro.
roles-unnamed = Role na walang pangalan
roles-held = { $count ->
    [one] { $count } miyembro
   *[other] { $count } miyembro
}
roles-held-everyone = lahat ng miyembro
roles-upgrade-title = May mga bagong role na
roles-upgrade-text = @everyone, mga permiso sa channel at voice, at mga role na maaaring burahin. Mananatili ang bawat role, at nananatili sa mga pribadong channel kung sino ang makakabasa.
roles-upgrade = Lumipat
roles-create = Gumawa ng Role
roles-lede = Nakukuha ng mga miyembro ang mga permiso ng bawat role na hawak nila. Ang role ay makakapamahala lang ng mga role na mas mababa rito, kaya mahalaga ang ayos: i-drag para ayusin.
roles-count = { $max ->
    [one] { $count } sa { $max } role
   *[other] { $count } sa { $max } role
}

## One role's pages

roles-back = Lahat ng Role
roles-everyone-lede = Ang hawak ng bawat miyembro bago ang anumang role. Maaaring dagdagan ito ng role, hindi bawasan.
roles-custom-colour = Custom na kulay
roles-preview-unnamed = bagong role
roles-new = Bagong Role
roles-read-only = Kapantay o mas mataas ang role na ito kaysa sa iyo, kaya makikita mo ito pero hindi mapapalitan.
roles-name = Pangalan ng Role
roles-colour = Kulay ng Role
roles-display-separately = Ipakita nang hiwalay ang mga miyembro
    .desc = Ilista ang mga miyembro nito sa ilalim ng pangalan ng role sa listahan ng miyembro.
roles-mentionable = Payagan ang sinuman na mag-mention sa role na ito
    .desc = Kung hindi, mga miyembro lang na puwedeng mag-mention ng @everyone ang makakapag-notify nito.
roles-access = Access
roles-access-every-channel = Bawat channel
roles-access-only = #{ $channel } lang
roles-access-hint = Ang role na nakasaklaw sa pribadong channel ay ang access list ng channel na iyon: ang paghawak nito ang nagpapahintulot na makabasa doon. Hindi na ito mapapalitan kapag nagawa na ang role.
roles-access-scoped = #{ $channel } lang. Ang paghawak sa role na ito ang nagpapahintulot na makabasa sa channel na iyon.
roles-access-everywhere = Bawat channel.
roles-permissions-lede = Maaari mo lang i-on ang mga permisong hawak mo mismo.
roles-all-hold = Hawak na ng lahat ang role na ito.
roles-no-matches = Walang tugma.
roles-cancel = Kanselahin
roles-adding = Dinadagdag...
roles-add = Idagdag
roles-add-count = Idagdag ang { $count }
roles-nobody = Wala pang may hawak ng role na ito.
roles-remove = Alisin sa role
roles-members = Mga Miyembro
roles-add-members = Magdagdag ng mga Miyembro
roles-delete = Burahin ang Role

## Deleting a role, and switching a community to the new roles

roles-new-name = bagong role
roles-this-role = ang role na ito
roles-delete-title = Burahin ang role
roles-delete-text = { $holders ->
    [0] Burahin ang { $name }? Hindi na ito mababawi.
    [one] Burahin ang { $name }? Mawawala sa miyembrong may hawak nito ang mga permiso nito. Hindi na ito mababawi.
   *[other] Burahin ang { $name }? Mawawala sa { $holders } miyembrong may hawak nito ang mga permiso nito. Hindi na ito mababawi.
}
roles-switch-title = Lumipat sa mga bagong role
roles-switch-text = Nagdaragdag ng @everyone, mga permiso sa channel at pagbura ng role. Mananatili ang bawat role. Ang mga miyembrong nasa mas lumang Vector ay mananatili sa mga role bago ang paglipat at hindi makikita ang mga susunod na pagbabago hanggang mag-update sila.
roles-switch = Lumipat
roles-name-required = Kailangan ng pangalan ng role
roles-change-failed = Hindi mapalitan ang mga role
roles-holders-failed = Hindi mapalitan kung sino ang may hawak ng role na ito
