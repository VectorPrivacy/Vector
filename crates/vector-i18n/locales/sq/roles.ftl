### sq: machine-drafted, awaiting review by native speakers.

roles-section-role-list = Lista e roleve
    .keys = role roli lista e roleve renditja rangu krijo lejet

roles-section-everyone-permissions = Lejet
    .keys = të gjithë everyone roli lejet përjashto ban nxirr kick menaxho

roles-section-role-display = Shfaqja
    .keys = roli emri ngjyra qasja kanali shtrirja

roles-section-role-permissions = Lejet
    .keys = roli lejet përjashto ban nxirr kick menaxho

roles-section-role-members = Anëtarët
    .keys = roli anëtarët mbajtësit cakto jep

roles-perm-manage-community = Menaxho komunitetin
    .desc = Ndrysho emrin, ikonën dhe përshkrimin e komunitetit.

roles-perm-manage-channels = Menaxho kanalet
    .desc = Krijo, riemërto dhe fshi kanale.

roles-perm-manage-roles = Menaxho rolet
    .desc = Krijo dhe ndrysho role nën rolin e vet, dhe jepua anëtarëve.

roles-perm-create-invites = Krijo ftesa
    .desc = Krijo lidhje ftese dhe fto njerëz drejtpërdrejt.

roles-perm-view-audit-log = Shiko regjistrin e auditimit
    .desc = Shiko regjistrin e veprimeve të moderimit dhe të menaxhimit.

roles-perm-kick = Nxirr anëtarë
    .desc = Hiq anëtarë me rol më të ulët. Kush nxirret mund të bashkohet sërish.

roles-perm-ban = Përjashto anëtarë
    .desc = Përjashto anëtarë me rol më të ulët: nuk shkruajnë më dhe humbin qasjen përgjithmonë.

roles-perm-manage-messages = Menaxho mesazhet
    .desc = Fshih mesazhet e anëtarëve me rol më të ulët.

roles-perm-pin = Fikso mesazhe
    .desc = Fikso mesazhe në një kanal që t’i shohin të gjithë.

roles-perm-manage-threads = Menaxho diskutimet
    .desc = Kyç postime, ndrysho titullin dhe etiketat e çdo postimi.

roles-perm-timeout = Pezullo anëtarë
    .desc = Hiqu fjalën për njëfarë kohe anëtarëve me rol më të ulët.

roles-perm-manage-nicknames = Menaxho nofkat
    .desc = Ndrysho nofkat e anëtarëve me rol më të ulët.

roles-perm-view-channels = Shiko kanalet
    .desc = Shiko kanalet dhe lexo çfarë postohet në to.
roles-perm-view-channels-locks = Kur është joaktiv, kanalet bëhen private: mund t’i lexojnë vetëm rolet dhe anëtarët që lejon kanali.

roles-perm-send = Dërgo mesazhe
    .desc = Posto në kanale.

roles-perm-threads = Shkruaj në diskutime
    .desc = Përgjigju në diskutime.

roles-perm-attach = Bashkëngjit skedarë
    .desc = Ndaj imazhe, video dhe skedarë.

roles-perm-react = Shto reagime
    .desc = Reago ndaj mesazheve.

roles-perm-history = Lexo historikun e mesazheve
    .desc = Lexo çfarë është postuar para se të fitohej qasja në kanal.

roles-perm-connect = Lidhu
    .desc = Bashkohu në telefonata.

roles-perm-speak = Fol
    .desc = Fol në telefonata.

roles-perm-video = Video
    .desc = Ndaj kamerën ose ekranin në telefonata.

roles-perm-priority = Folës me përparësi
    .desc = Dëgjohet më fort se të tjerët gjatë të folurit.

roles-perm-mute = Çaktivizo mikrofonin e anëtarëve
    .desc = Çaktivizo mikrofonin e anëtarëve me rol më të ulët në telefonata.

roles-perm-deafen = Çaktivizo zërin e anëtarëve
    .desc = Çaktivizo zërin e anëtarëve me rol më të ulët në telefonata.

roles-perm-move = Zhvendos anëtarë
    .desc = Zhvendos nga një telefonatë në tjetrën anëtarë me rol më të ulët.

roles-perm-mention-everyone = Përmend @everyone
    .desc = Njofto të gjithë përnjëherë dhe përmend çdo rol.

roles-perm-change-nickname = Ndrysho nofkën
    .desc = Zgjidh emrin me të cilin njihesh në këtë komunitet.

roles-group-community = Komuniteti

roles-group-moderation = Moderimi

roles-group-channels = Kanalet

roles-group-voice = Zëri

roles-group-chat = Biseda

roles-title = Rolet

roles-loading = Po ngarkohet...

roles-private-channel = një kanal privat

roles-owner = Pronari

roles-none = Ende s’ka role. Krijo një për t’u dhënë leje anëtarëve.

roles-unnamed = Rol pa emër

roles-held = { $count ->
    [one] { $count } anëtar
   *[other] { $count } anëtarë
}

roles-held-everyone = të gjithë anëtarët

roles-upgrade-title = Ka role të reja

roles-upgrade-text = @everyone, leje për kanalet dhe zërin, dhe role që mund t’i fshish. Ruhen të gjitha rolet, dhe kanalet private i lexojnë po ata që i lexonin.

roles-upgrade = Kalo

roles-create = Krijo rol

roles-lede = Anëtarët marrin lejet e çdo roli që kanë. Një rol mund të menaxhojë vetëm rolet nën të, prandaj renditja ka rëndësi: zvarriti për t’i renditur.

roles-count = { $max ->
    [one] { $count } nga { $max } rol
   *[other] { $count } nga { $max } role
}

roles-back = Të gjitha rolet

roles-everyone-lede = Çfarë ka çdo anëtar para çdo roli. Një rol mund të shtojë leje, por kurrë t’i heqë këto.

roles-custom-colour = Ngjyrë e personalizuar

roles-preview-unnamed = rol i ri

roles-new = Rol i ri

roles-read-only = Ky rol është në nivelin tënd ose më lart, prandaj mund ta shohësh, por jo ta ndryshosh.

roles-name = Emri i rolit

roles-colour = Ngjyra e rolit

roles-display-separately = Shfaqi anëtarët veçmas
    .desc = Rendit anëtarët e tij nën emrin e rolit në listën e anëtarëve.

roles-mentionable = Lejo këdo ta përmendë këtë rol
    .desc = Përndryshe, njoftim i dërgojnë vetëm anëtarët që mund të përmendin @everyone.

roles-access = Qasja

roles-access-every-channel = Çdo kanal

roles-access-only = Vetëm #{ $channel }

roles-access-hint = Një rol i lidhur me një kanal privat është lista e qasjes së atij kanali: kush e ka rolin, mund të lexojë aty. Kjo nuk ndryshohet dot pasi roli të krijohet.

roles-access-scoped = Vetëm #{ $channel }. Kush e ka këtë rol, mund ta lexojë atë kanal.

roles-access-everywhere = Çdo kanal.

roles-permissions-lede = Mund të aktivizosh vetëm lejet që ke edhe vetë.

roles-all-hold = Të gjithë e kanë tashmë këtë rol.

roles-no-matches = Nuk u gjet asgjë.

roles-cancel = Anulo

roles-adding = Po shtohet...

roles-add = Shto

roles-add-count = Shto { $count }

roles-nobody = Ende askush nuk e ka këtë rol.

roles-remove = Hiq nga roli

roles-members = Anëtarët

roles-add-members = Shto anëtarë

roles-delete = Fshi rolin

roles-new-name = rol i ri

roles-this-role = ky rol

roles-delete-title = Fshi rolin

roles-delete-text = { $holders ->
    [0] Të fshihet { $name }? Ky veprim nuk mund të zhbëhet.
    [one] Të fshihet { $name }? Anëtari që e ka do t’i humbë lejet e rolit. Ky veprim nuk mund të zhbëhet.
   *[other] Të fshihet { $name }? { $holders } anëtarë që e kanë do t’i humbin lejet e rolit. Ky veprim nuk mund të zhbëhet.
}

roles-switch-title = Kalo te rolet e reja

roles-switch-text = Shton @everyone, lejet e kanaleve dhe fshirjen e roleve. Ruhen të gjitha rolet. Anëtarët me një version më të vjetër të Vector mbajnë rolet e para kalimit dhe nuk do t’i shohin ndryshimet e mëvonshme derisa ta përditësojnë.

roles-switch = Kalo

roles-name-required = Roli duhet të ketë një emër

roles-change-failed = Rolet nuk u ndryshuan dot

roles-holders-failed = Nuk u ndryshua dot kush e ka këtë rol
