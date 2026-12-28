### eo: machine-drafted, awaiting review by native speakers.

roles-section-role-list = Listo de roloj
    .keys = roloj rolo listo ordo rango krei permesoj roles

roles-section-everyone-permissions = Permesoj
    .keys = ĉiuj everyone rolo permesoj forbari forpeli administri

roles-section-role-display = Aspekto
    .keys = rolo nomo koloro aliro kanalo aspekto montri

roles-section-role-permissions = Permesoj
    .keys = rolo permesoj forbari forpeli administri

roles-section-role-members = Membroj
    .keys = rolo membroj havantoj aldoni doni atribui

roles-perm-manage-community = Administri la komunumon
    .desc = Ŝanĝi la nomon, bildeton kaj priskribon de la komunumo.

roles-perm-manage-channels = Administri kanalojn
    .desc = Krei, renomi kaj forigi kanalojn.

roles-perm-manage-roles = Administri rolojn
    .desc = Krei kaj redakti rolojn sub la propra, kaj doni ilin al membroj.

roles-perm-create-invites = Krei invitojn
    .desc = Krei invitligilojn kaj rekte inviti homojn.

roles-perm-view-audit-log = Vidi la protokolon de agoj
    .desc = Vidi, kiu faris kion por moderigi kaj administri la komunumon.

roles-perm-kick = Forpeli membrojn
    .desc = Forpeli membrojn kun pli malalta rolo. Forpelito povas realiĝi.

roles-perm-ban = Forbari membrojn
    .desc = Forbari membrojn kun pli malalta rolo. Ili ne plu povas skribi kaj por ĉiam perdas aliron.

roles-perm-manage-messages = Administri mesaĝojn
    .desc = Kaŝi mesaĝojn de membroj kun pli malalta rolo.

roles-perm-pin = Alpingli mesaĝojn
    .desc = Alpingli mesaĝojn en kanalo, por ke ĉiuj vidu ilin.

roles-perm-manage-threads = Administri fadenojn
    .desc = Ŝlosi afiŝojn kaj redakti la titolon kaj etikedojn de ajna afiŝo.

roles-perm-timeout = Portempe silentigi membrojn
    .desc = Dum iom da tempo ne lasi membrojn kun pli malalta rolo skribi.

roles-perm-manage-nicknames = Administri kromnomojn
    .desc = Ŝanĝi la kromnomojn de membroj kun pli malalta rolo.

roles-perm-view-channels = Vidi kanalojn
    .desc = Vidi kanalojn kaj legi iliajn mesaĝojn.
roles-perm-view-channels-locks = Dum ĝi estas malŝaltita, kanaloj fariĝas privataj: nur la roloj kaj membroj, al kiuj kanalo permesas, povas legi ĝin.

roles-perm-send = Sendi mesaĝojn
    .desc = Skribi en kanaloj.

roles-perm-threads = Skribi en fadenoj
    .desc = Respondi en fadenoj.

roles-perm-attach = Aldoni dosierojn
    .desc = Sendi bildojn, videojn kaj dosierojn.

roles-perm-react = Aldoni reagojn
    .desc = Reagi al mesaĝoj.

roles-perm-history = Legi pli fruajn mesaĝojn
    .desc = Legi tion, kio aperis en kanalo antaŭ ol ĝi iĝis videbla al la membro.

roles-perm-connect = Konektiĝi
    .desc = Aliĝi al vokoj.

roles-perm-speak = Paroli
    .desc = Paroli en vokoj.

roles-perm-video = Video
    .desc = Montri sian kameraon aŭ ekranon en vokoj.

roles-perm-priority = Paroli kun prioritato
    .desc = Esti pli bone aŭdata, kiam aliaj parolas samtempe.

roles-perm-mute = Silentigi membrojn
    .desc = Malŝalti en vokoj la mikrofonon de membroj kun pli malalta rolo.

roles-perm-deafen = Surdigi membrojn
    .desc = Malŝalti en vokoj la sonon por membroj kun pli malalta rolo.

roles-perm-move = Movi membrojn
    .desc = Movi membrojn kun pli malalta rolo de unu voko al alia.

roles-perm-mention-everyone = Mencii @everyone
    .desc = Sciigi ĉiujn samtempe kaj mencii ajnan rolon.

roles-perm-change-nickname = Ŝanĝi la propran kromnomon
    .desc = Elekti, kiel nomiĝi en ĉi tiu komunumo.

roles-group-community = Komunumo

roles-group-moderation = Moderigado

roles-group-channels = Kanaloj

roles-group-voice = Voĉo

roles-group-chat = Babilado

roles-title = Roloj

roles-loading = Ŝargado…

roles-private-channel = privata kanalo

roles-owner = Posedanto

roles-none = Ankoraŭ neniu rolo. Kreu unu por doni permesojn al membroj.

roles-unnamed = Sennoma rolo

roles-held = { $count ->
    [one] { $count } membro
   *[other] { $count } membroj
}

roles-held-everyone = ĉiuj membroj

roles-upgrade-title = Aperis novaj roloj

roles-upgrade-text = @everyone, permesoj por kanaloj kaj voĉo, kaj roloj, kiujn eblas forigi. Ĉiuj nunaj roloj restos, kaj privatajn kanalojn legos la samaj homoj kiel antaŭe.

roles-upgrade = Transiri

roles-create = Krei rolon

roles-lede = Membro havas la permesojn de ĉiuj siaj roloj. Rolo povas administri nur tiujn sub si, do la ordo gravas: trenu la rolojn por reordigi ilin.

roles-count = { $max ->
    [one] { $count } el { $max } rolo
   *[other] { $count } el { $max } roloj
}

roles-back = Ĉiuj roloj

roles-everyone-lede = Tion rajtas ĉiu membro eĉ sen rolo. Rolo povas aldoni permesojn, sed neniam forpreni ilin.

roles-custom-colour = Propra koloro

roles-preview-unnamed = nova rolo

roles-new = Nova rolo

roles-read-only = Ĉi tiu rolo ne estas sub via propra, do vi povas vidi ĝin, sed ne ŝanĝi.

roles-name = Nomo de la rolo

roles-colour = Koloro de la rolo

roles-display-separately = Montri la membrojn aparte
    .desc = En la membrolisto, montri ilin sub la nomo de la rolo.

roles-mentionable = Permesi al ĉiuj mencii ĉi tiun rolon
    .desc = Alie nur membroj, kiuj rajtas mencii @everyone, povas per ĝi sendi sciigon.

roles-access = Aliro

roles-access-every-channel = Ĉiuj kanaloj

roles-access-only = Nur #{ $channel }

roles-access-hint = Rolo por privata kanalo decidas, kiu povas legi tiun kanalon: nur tiuj, kiuj havas la rolon. Post la kreo de la rolo tio ne plu ŝanĝeblas.

roles-access-scoped = Nur #{ $channel }. Nur tiuj, kiuj havas ĉi tiun rolon, povas legi la kanalon.

roles-access-everywhere = Ĉiuj kanaloj.

roles-permissions-lede = Vi povas ŝalti nur permesojn, kiujn vi mem havas.

roles-all-hold = Ĉiuj jam havas ĉi tiun rolon.

roles-no-matches = Nenio trovita.

roles-cancel = Nuligi

roles-adding = Aldonado…

roles-add = Aldoni

roles-add-count = Aldoni { $count }

roles-nobody = Ankoraŭ neniu havas ĉi tiun rolon.

roles-remove = Forpreni la rolon

roles-members = Membroj

roles-add-members = Aldoni membrojn

roles-delete = Forigi la rolon

roles-new-name = nova rolo

roles-this-role = sennoma rolo

roles-delete-title = Forigi rolon

roles-delete-text = { $holders ->
    [0] Ĉu forigi la rolon “{ $name }”? Tio ne estas malfarebla.
    [one] Ĉu forigi la rolon “{ $name }”? La membro, kiu havas ĝin, perdos ĝiajn permesojn. Tio ne estas malfarebla.
   *[other] Ĉu forigi la rolon “{ $name }”? La { $holders } membroj, kiuj havas ĝin, perdos ĝiajn permesojn. Tio ne estas malfarebla.
}

roles-switch-title = Transiri al la novaj roloj

roles-switch-text = Tio aldonas @everyone, permesojn por kanaloj kaj la eblon forigi rolojn. Ĉiuj nunaj roloj restos. Membroj kun pli malnova Vector daŭre havos la antaŭajn rolojn kaj ne vidos postajn ŝanĝojn, ĝis ili ĝisdatigos ĝin.

roles-switch = Transiri

roles-name-required = Rolo bezonas nomon

roles-change-failed = Ne eblis ŝanĝi la rolojn

roles-holders-failed = Ne eblis ŝanĝi, kiu havas ĉi tiun rolon
