### ro: machine-drafted, awaiting review by native speakers.

roles-section-role-list = Lista de roluri
    .keys = roluri rol listă ordine rang creează permisiuni

roles-section-everyone-permissions = Permisiuni
    .keys = toți rol permisiuni ban interzice dă afară elimină gestionează

roles-section-role-display = Afișare
    .keys = rol nume culoare acces canal domeniu

roles-section-role-permissions = Permisiuni
    .keys = rol permisiuni ban interzice dă afară elimină gestionează

roles-section-role-members = Membri
    .keys = rol membri deținători atribuie oferă

roles-perm-manage-community = Gestionează comunitatea
    .desc = Schimbă numele, pictograma și descrierea comunității.

roles-perm-manage-channels = Gestionează canalele
    .desc = Creează, redenumește și șterge canale.

roles-perm-manage-roles = Gestionează rolurile
    .desc = Creează și editează roluri aflate sub al lor și le acordă membrilor.

roles-perm-create-invites = Creează invitații
    .desc = Face linkuri de invitație și invită direct persoane.

roles-perm-view-audit-log = Vezi jurnalul de audit
    .desc = Vede evidența acțiunilor de moderare și gestionare.

roles-perm-kick = Dă afară membri
    .desc = Dă afară membrii cu rang inferior. Cine este dat afară poate intra din nou.

roles-perm-ban = Dă ban membrilor
    .desc = Dă ban membrilor cu rang inferior: nu mai pot scrie și pierd accesul definitiv.

roles-perm-manage-messages = Gestionează mesajele
    .desc = Ascunde mesajele membrilor cu rang inferior.

roles-perm-pin = Fixează mesaje
    .desc = Fixează mesaje într-un canal pentru ca toți să le vadă.
roles-perm-manage-threads = Gestionează firele
    .desc = Blochează postări și editează titlul și etichetele oricăreia.

roles-perm-timeout = Suspendă temporar membri
    .desc = Suspendă pentru o vreme membrii cu rang inferior.

roles-perm-manage-nicknames = Gestionează poreclele
    .desc = Schimbă poreclele membrilor cu rang inferior.

roles-perm-view-channels = Vezi canalele
    .desc = Vede canalele și citește ce se postează în ele.
roles-perm-view-channels-locks = Cât timp e dezactivat, canalele devin private: le pot citi doar rolurile și membrii cărora canalul le dă acces.

roles-perm-send = Trimite mesaje
    .desc = Postează în canale.

roles-perm-threads = Trimite în fire
    .desc = Răspunde în fire de discuție.

roles-perm-attach = Atașează fișiere
    .desc = Partajează imagini, videoclipuri și fișiere.

roles-perm-react = Adaugă reacții
    .desc = Reacționează la mesaje.

roles-perm-history = Citește istoricul mesajelor
    .desc = Citește ce s-a postat înainte să poată vedea un canal.

roles-perm-connect = Conectare
    .desc = Intră în apeluri.

roles-perm-speak = Vorbește
    .desc = Vorbește în apeluri.

roles-perm-video = Video
    .desc = Își partajează camera sau ecranul în apeluri.

roles-perm-priority = Vorbitor prioritar
    .desc = Este auzit peste ceilalți cât timp vorbesc.

roles-perm-mute = Oprește microfonul membrilor
    .desc = Oprește microfonul membrilor cu rang inferior în apeluri.

roles-perm-deafen = Oprește sunetul membrilor
    .desc = Oprește sunetul membrilor cu rang inferior în apeluri.

roles-perm-move = Mută membri
    .desc = Mută membrii cu rang inferior între apeluri.

roles-perm-mention-everyone = Menționează @everyone
    .desc = Notifică pe toți odată și menționează orice rol.

roles-perm-change-nickname = Schimbă porecla
    .desc = Alege numele folosit în această comunitate.

roles-group-community = Comunitate

roles-group-moderation = Moderare

roles-group-channels = Canale

roles-group-voice = Voce

roles-group-chat = Conversații

roles-title = Roluri

roles-loading = Se încarcă...

roles-private-channel = un canal privat

roles-owner = Proprietar

roles-none = Încă nu există roluri. Creează unul pentru a începe să acorzi permisiuni membrilor.

roles-unnamed = Rol fără nume

roles-held = { $count ->
    [one] { $count } membru
    [few] { $count } membri
   *[other] { $count } de membri
}

roles-held-everyone = toți membrii

roles-upgrade-title = Sunt disponibile roluri noi

roles-upgrade-text = @everyone, permisiuni pentru canale și voce și roluri pe care le poți șterge. Toate rolurile se păstrează, iar canalele private își păstrează cine le poate citi.

roles-upgrade = Treci

roles-create = Creează rol

roles-lede = Membrii primesc permisiunile tuturor rolurilor pe care le au. Un rol poate gestiona doar rolurile aflate sub el, deci ordinea contează: trage pentru a aranja.

roles-count = { $max ->
    [one] { $count } din { $max } rol
    [few] { $count } din { $max } roluri
   *[other] { $count } din { $max } de roluri
}

roles-back = Toate rolurile

roles-everyone-lede = Ce au toți membrii înainte de orice rol. Un rol poate doar să adauge, niciodată să ia.

roles-custom-colour = Culoare personalizată

roles-preview-unnamed = rol nou

roles-new = Rol nou

roles-read-only = Acest rol este egal sau mai sus decât al tău, deci îl poți vedea, dar nu îl poți schimba.

roles-name = Numele rolului

roles-colour = Culoarea rolului

roles-display-separately = Arată membrii separat
    .desc = Listează membrii săi sub numele rolului în lista de membri.

roles-mentionable = Permite oricui să menționeze acest rol
    .desc = Altfel îl notifică doar membrii care pot menționa @everyone.

roles-access = Acces

roles-access-every-channel = Toate canalele

roles-access-only = Doar #{ $channel }

roles-access-hint = Un rol al unui canal privat îi controlează accesul: doar cine are rolul îl poate citi. Nu se mai poate schimba după crearea rolului.

roles-access-scoped = Doar #{ $channel }: cine are acest rol poate citi canalul.

roles-access-everywhere = Toate canalele.

roles-permissions-lede = Poți activa doar permisiunile pe care le ai și tu.

roles-all-hold = Toată lumea are deja acest rol.

roles-no-matches = Niciun rezultat.

roles-cancel = Anulează

roles-adding = Se adaugă...

roles-add = Adaugă

roles-add-count = Adaugă { $count }

roles-nobody = Încă nimeni nu are acest rol.

roles-remove = Elimină din rol

roles-members = Membri

roles-add-members = Adaugă membri

roles-delete = Șterge rolul

roles-new-name = rol nou

roles-this-role = acest rol

roles-delete-title = Șterge rolul

roles-delete-text = { $holders ->
    [0] Ștergi { $name }? Acțiunea nu poate fi anulată.
    [one] Ștergi { $name }? Membrul care îl are pierde permisiunile lui. Acțiunea nu poate fi anulată.
    [few] Ștergi { $name }? Cei { $holders } membri care îl au pierd permisiunile lui. Acțiunea nu poate fi anulată.
   *[other] Ștergi { $name }? Cei { $holders } de membri care îl au pierd permisiunile lui. Acțiunea nu poate fi anulată.
}

roles-switch-title = Treci la rolurile noi

roles-switch-text = Adaugă @everyone, permisiuni pentru canale și ștergerea rolurilor. Toate rolurile se păstrează. Membrii cu un Vector mai vechi păstrează rolurile de dinainte de trecere și nu vor vedea modificările ulterioare până nu actualizează.

roles-switch = Treci

roles-name-required = Un rol are nevoie de un nume

roles-change-failed = Rolurile nu au putut fi schimbate

roles-holders-failed = Nu s-a putut schimba cine are acest rol
