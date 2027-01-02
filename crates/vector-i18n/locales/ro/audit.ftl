### ro: machine-drafted, awaiting review by native speakers.

audit-family-all = Toate acțiunile

audit-family-community = Comunitate

audit-family-roles = Roluri

audit-family-members = Membri

audit-family-channels = Canale

audit-family-messages = Mesaje

audit-family-voice = Voce

audit-someone = Cineva

audit-deleted-role = un rol șters

audit-private-channel = un canal privat

audit-unknown-category = o categorie

audit-permission-unknown = Permisiunea { $bit }

audit-community-create = { $actor } a creat comunitatea

audit-community-update = { $actor } a actualizat comunitatea

audit-roles-activate = { $actor } a trecut comunitatea la noile roluri

audit-everyone-update = { $actor } a schimbat ce poate face { $role }

audit-role-create = { $actor } a creat rolul { $role }

audit-role-update = { $actor } a actualizat rolul { $role }

audit-role-delete = { $actor } a șters rolul { $role }

audit-member-role-give = { $actor } i-a dat lui { $member } rolul { $role }

audit-member-role-take = { $actor } i-a luat lui { $member } rolul { $role }

audit-member-roles-update = { $actor } a schimbat rolurile lui { $member }

audit-member-ban = { $actor } i-a dat ban lui { $member }

audit-member-unban = { $actor } i-a scos banul lui { $member }

audit-banlist-update = { $actor } a actualizat lista de banuri

audit-member-kick = { $actor } a dat afară utilizatorul { $member }

audit-member-timeout = { $actor } a suspendat temporar utilizatorul { $member }

audit-member-timeout-until = { $actor } a suspendat temporar utilizatorul { $member } până la { $until }

audit-member-timeout-remove = { $actor } a ridicat suspendarea temporară a lui { $member }

audit-nick-set-own = { $actor } și-a setat porecla la { $nick }

audit-nick-set = { $actor } a setat porecla lui { $member } la { $nick }

audit-nick-remove-own = { $actor } și-a eliminat porecla

audit-nick-remove = { $actor } a eliminat porecla lui { $member }

audit-channel-create = { $actor } a creat canalul { $channel }

audit-channel-create-private = { $actor } a creat canalul privat { $channel }

audit-channel-create-voice = { $actor } a creat canalul vocal { $channel }

audit-channel-create-private-voice = { $actor } a creat canalul vocal privat { $channel }

audit-channel-update = { $actor } a actualizat { $channel }

audit-channel-delete = { $actor } a șters canalul { $channel }

audit-category-create = { $actor } a creat categoria { $category }

audit-category-update = { $actor } a actualizat categoria { $category }

audit-category-delete = { $actor } a șters categoria { $category }

audit-overwrite-create = { $actor } a setat permisiuni pentru { $target } în { $channel }

audit-overwrite-update = { $actor } a schimbat permisiunile pentru { $target } în { $channel }

audit-overwrite-delete = { $actor } a șters permisiunile pentru { $target } în { $channel }

audit-channel-sync = { $actor } a sincronizat { $channel } cu { $category }

audit-channel-unsync = { $actor } a desincronizat { $channel } de categoria sa

audit-message-pin = { $actor } a fixat un mesaj de la { $author } în { $channel }

audit-message-unpin = { $actor } a anulat fixarea unui mesaj de la { $author } în { $channel }

audit-pins-update = { $actor } a schimbat mesajele fixate în { $channel }

audit-message-delete = { $actor } a șters un mesaj de la { $author } în { $channel }

audit-invite-create = { $count ->
    [one] { $actor } a creat un link de invitație
    [few] { $actor } a creat { $count } linkuri de invitație
   *[other] { $actor } a creat { $count } de linkuri de invitație
}

audit-invite-delete = { $count ->
    [one] { $actor } a revocat un link de invitație
    [few] { $actor } a revocat { $count } linkuri de invitație
   *[other] { $actor } a revocat { $count } de linkuri de invitație
}

audit-keys-lockdown = { $actor } a blocat comunitatea și i-a reînnoit cheile

audit-keys-rotate = { $actor } a reînnoit cheile comunității

audit-voice-mute = { $actor } i-a oprit microfonul lui { $member } în { $channel }

audit-voice-unmute = { $actor } i-a pornit microfonul lui { $member } în { $channel }

audit-voice-deafen = { $actor } i-a oprit sunetul lui { $member } în { $channel }

audit-voice-undeafen = { $actor } i-a pornit sunetul lui { $member } în { $channel }

audit-voice-move = { $actor } a mutat utilizatorul { $member } în { $channel }

audit-voice-disconnect = { $actor } a deconectat utilizatorul { $member } din { $channel }

audit-unknown = { $actor } a făcut o modificare

audit-view-chat = Text

audit-view-voice = Voce

audit-view-forum = Forum

audit-colour-none = niciuna

audit-detail-rename = Nume: { $old } → { $new }

audit-detail-name = Nume: { $new }

audit-detail-description = A schimbat descrierea

audit-detail-description-removed = A eliminat descrierea

audit-detail-topic = Subiect: { $topic }

audit-detail-topic-removed = A eliminat subiectul

audit-detail-icon-added = A adăugat pictograma

audit-detail-icon-removed = A eliminat pictograma

audit-detail-icon-changed = A schimbat pictograma

audit-detail-banner-added = A adăugat bannerul

audit-detail-banner-removed = A eliminat bannerul

audit-detail-banner-changed = A schimbat bannerul

audit-detail-landing = Membrii noi încep în { $channel }

audit-detail-landing-default = Membrii noi încep în canalul implicit

audit-detail-system-off = A dezactivat mesajele de alăturare și părăsire

audit-detail-system = Mesajele de alăturare și părăsire merg în { $channel }

audit-detail-system-default = Mesajele de alăturare și părăsire merg în canalul implicit

audit-detail-relay-added = A adăugat releul { $relay }

audit-detail-relay-removed = A eliminat releul { $relay }

audit-detail-voice-relay-added = A adăugat releul vocal { $relay }

audit-detail-voice-relay-removed = A eliminat releul vocal { $relay }

audit-detail-recolour = Culoare: { $old } → { $new }

audit-detail-colour = Culoare: { $new }

audit-detail-permissions = Permisiuni: { $list }

audit-detail-granted = Acordate: { $list }

audit-detail-revoked = Revocate: { $list }

audit-detail-allowed = Permise: { $list }

audit-detail-unallowed = Nu mai sunt permise: { $list }

audit-detail-denied = Refuzate: { $list }

audit-detail-undenied = Nu mai sunt refuzate: { $list }

audit-detail-position = A mutat-o în listă

audit-detail-display = Afișat separat în lista de membri

audit-detail-display-off = Nu mai este afișat separat în lista de membri

audit-detail-mentionable = Oricine îl poate menționa

audit-detail-mentionable-off = Nu mai poate fi menționat de toți

audit-detail-view = Tip: { $old } → { $new }

audit-detail-private = L-a făcut privat

audit-detail-moved = Mutat în { $category }

audit-detail-uncategorised = Scos din categoria sa

audit-detail-role-added = A adăugat { $role }

audit-detail-role-removed = A eliminat { $role }

audit-detail-no-roles = Nu are roluri

audit-detail-roles = Are { $roles }

audit-detail-renick = Poreclă: { $old } → { $new }

audit-detail-nick-removed = Înainte: { $old }

audit-detail-no-bans = Nimeni nu are ban

audit-detail-bans = Cu ban: { $members }

audit-detail-partial = Ce a fost înainte s-a compactat când au fost reînnoite cheile comunității, așa că nu se știe ce s-a schimbat.

audit-just-now = Chiar acum

audit-minutes-ago = { $count ->
    [one] Acum un minut
    [few] Acum { $count } minute
   *[other] Acum { $count } de minute
}

audit-today-at = Azi la { $time }

audit-yesterday-at = Ieri la { $time }
