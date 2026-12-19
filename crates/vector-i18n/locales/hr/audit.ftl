### Zapisnik aktivnosti zajednice: svaki unos kao rečenica, pojedinosti koje otvara i filtar.
### Imena u rečenici ($actor, $member, $role, $channel i slično) prikazuju se podebljano.

## Filtar

audit-family-all = Sve radnje
audit-family-community = Zajednica
audit-family-roles = Uloge
audit-family-members = Članovi
audit-family-channels = Kanali
audit-family-messages = Poruke
audit-family-voice = Glas

## Imena koja zamjenjuju ono što se ne može imenovati

audit-someone = Netko
audit-deleted-role = izbrisana uloga
audit-private-channel = privatni kanal
audit-unknown-category = kategorija
audit-permission-unknown = Dopuštenje { $bit }

## Rečenice. $actor je tko je to učinio.

audit-community-create = { $actor } je izradio zajednicu
audit-community-update = { $actor } je ažurirao zajednicu
audit-roles-activate = { $actor } je prebacio zajednicu na nove uloge
audit-everyone-update = { $actor } je promijenio što { $role } može raditi
audit-role-create = { $actor } je izradio ulogu { $role }
audit-role-update = { $actor } je ažurirao ulogu { $role }
audit-role-delete = { $actor } je izbrisao ulogu { $role }
audit-member-role-give = { $actor } je dodijelio člana { $member } ulozi { $role }
audit-member-role-take = { $actor } je uklonio ulogu { $role } članu { $member }
audit-member-roles-update = { $actor } je promijenio uloge člana { $member }
audit-member-ban = { $actor } je banirao člana { $member }
audit-member-unban = { $actor } je odbanirao člana { $member }
audit-banlist-update = { $actor } je ažurirao popis banova
audit-member-kick = { $actor } je izbacio člana { $member }
audit-member-timeout = { $actor } je privremeno utišao člana { $member }
audit-member-timeout-until = { $actor } je privremeno utišao člana { $member } do { $until }
audit-member-timeout-remove = { $actor } je ukinuo privremeno utišavanje člana { $member }
audit-nick-set-own = { $actor } je postavio svoj nadimak na { $nick }
audit-nick-set = { $actor } je postavio nadimak člana { $member } na { $nick }
audit-nick-remove-own = { $actor } je uklonio svoj nadimak
audit-nick-remove = { $actor } je uklonio nadimak člana { $member }
audit-channel-create = { $actor } je izradio kanal { $channel }
audit-channel-create-private = { $actor } je izradio privatni kanal { $channel }
audit-channel-create-voice = { $actor } je izradio glasovni kanal { $channel }
audit-channel-create-private-voice = { $actor } je izradio privatni glasovni kanal { $channel }
audit-channel-update = { $actor } je ažurirao { $channel }
audit-channel-delete = { $actor } je izbrisao kanal { $channel }
audit-category-create = { $actor } je izradio kategoriju { $category }
audit-category-update = { $actor } je ažurirao kategoriju { $category }
audit-category-delete = { $actor } je izbrisao kategoriju { $category }
audit-overwrite-create = { $actor } je postavio dopuštenja za { $target } u { $channel }
audit-overwrite-update = { $actor } je promijenio dopuštenja za { $target } u { $channel }
audit-overwrite-delete = { $actor } je očistio dopuštenja za { $target } u { $channel }
audit-channel-sync = { $actor } je uskladio { $channel } s kategorijom { $category }
audit-channel-unsync = { $actor } je prekinuo usklađenost { $channel } s njegovom kategorijom
audit-message-pin = { $actor } je prikvačio poruku korisnika { $author } u { $channel }
audit-message-unpin = { $actor } je otkvačio poruku korisnika { $author } u { $channel }
audit-pins-update = { $actor } je promijenio prikvačene poruke u { $channel }
audit-message-delete = { $actor } je izbrisao poruku korisnika { $author } u { $channel }
audit-invite-create = { $count ->
    [one] { $actor } je izradio poveznicu za pozivnicu
    [few] { $actor } je izradio { $count } poveznice za pozivnice
   *[other] { $actor } je izradio { $count } poveznica za pozivnice
}
audit-invite-delete = { $count ->
    [one] { $actor } je opozvao poveznicu za pozivnicu
    [few] { $actor } je opozvao { $count } poveznice za pozivnice
   *[other] { $actor } je opozvao { $count } poveznica za pozivnice
}
audit-keys-lockdown = { $actor } je zaključao zajednicu i rotirao njezine ključeve
audit-keys-rotate = { $actor } je rotirao ključeve zajednice
audit-voice-mute = { $actor } je utišao člana { $member } u { $channel }
audit-voice-unmute = { $actor } je uključio zvuk članu { $member } u { $channel }
audit-voice-deafen = { $actor } je isključio zvuk članu { $member } u { $channel }
audit-voice-undeafen = { $actor } je vratio zvuk članu { $member } u { $channel }
audit-voice-move = { $actor } je premjestio člana { $member } u { $channel }
audit-voice-disconnect = { $actor } je odspojio člana { $member } iz { $channel }
audit-unknown = { $actor } je napravio promjenu

## Pojedinosti, jedan redak za svaku

audit-view-chat = Tekst
audit-view-voice = Glas
audit-view-forum = Forum
audit-colour-none = nema
audit-detail-rename = Naziv: { $old } → { $new }
audit-detail-name = Naziv: { $new }
audit-detail-description = Promijenjen opis
audit-detail-description-removed = Uklonjen opis
audit-detail-topic = Tema: { $topic }
audit-detail-topic-removed = Uklonjena tema
audit-detail-icon-added = Dodana ikona
audit-detail-icon-removed = Uklonjena ikona
audit-detail-icon-changed = Promijenjena ikona
audit-detail-banner-added = Dodan banner
audit-detail-banner-removed = Uklonjen banner
audit-detail-banner-changed = Promijenjen banner
audit-detail-landing = Novi članovi počinju u { $channel }
audit-detail-landing-default = Novi članovi počinju u zadanom kanalu
audit-detail-system-off = Isključene poruke o pridruživanju i odlasku
audit-detail-system = Poruke o pridruživanju i odlasku idu u { $channel }
audit-detail-system-default = Poruke o pridruživanju i odlasku idu u zadani kanal
audit-detail-relay-added = Dodan relej { $relay }
audit-detail-relay-removed = Uklonjen relej { $relay }
audit-detail-voice-relay-added = Dodan glasovni relej { $relay }
audit-detail-voice-relay-removed = Uklonjen glasovni relej { $relay }
audit-detail-recolour = Boja: { $old } → { $new }
audit-detail-colour = Boja: { $new }
audit-detail-permissions = Dopuštenja: { $list }
audit-detail-granted = Dodijeljeno: { $list }
audit-detail-revoked = Oduzeto: { $list }
audit-detail-allowed = Dopušteno: { $list }
audit-detail-unallowed = Više nije dopušteno: { $list }
audit-detail-denied = Zabranjeno: { $list }
audit-detail-undenied = Više nije zabranjeno: { $list }
audit-detail-position = Premješteno na popisu
audit-detail-display = Prikazuje se zasebno na popisu članova
audit-detail-display-off = Više se ne prikazuje zasebno na popisu članova
audit-detail-mentionable = Svatko je može spomenuti
audit-detail-mentionable-off = Više je ne može spomenuti svatko
audit-detail-view = Vrsta: { $old } → { $new }
audit-detail-private = Postavljeno kao privatno
audit-detail-moved = Premješteno u { $category }
audit-detail-uncategorised = Premješteno iz kategorije
audit-detail-role-added = Dodana { $role }
audit-detail-role-removed = Uklonjena { $role }
audit-detail-no-roles = Nema uloga
audit-detail-roles = Ima: { $roles }
audit-detail-renick = Nadimak: { $old } → { $new }
audit-detail-nick-removed = Bio je { $old }
audit-detail-no-bans = Nitko nije banovan
audit-detail-bans = Banovani: { $members }
audit-detail-partial = Ono što je prethodilo ovome sažeto je kad su ključevi zajednice rotirani, pa se ne zna što je promijenilo.

## Kad se unos dogodio

audit-just-now = Upravo sad
audit-minutes-ago = { $count ->
    [one] Prije minutu
    [few] Prije { $count } minute
   *[other] Prije { $count } minuta
}
audit-today-at = Danas u { $time }
audit-yesterday-at = Jučer u { $time }
