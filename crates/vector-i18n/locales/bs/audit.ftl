### bs: machine-drafted, awaiting review by native speakers.

audit-family-all = Sve radnje

audit-family-community = Zajednica

audit-family-roles = Uloge

audit-family-members = Članovi

audit-family-channels = Kanali

audit-family-messages = Poruke

audit-family-voice = Glas

audit-someone = Neko

audit-deleted-role = izbrisana uloga

audit-private-channel = privatni kanal

audit-unknown-category = kategorija

audit-permission-unknown = Dozvola { $bit }

audit-community-create = { $actor } kreira zajednicu

audit-community-update = { $actor } mijenja podatke o zajednici

audit-roles-activate = { $actor } prebacuje zajednicu na nove uloge

audit-everyone-update = { $actor } mijenja šta smije uloga { $role }

audit-role-create = { $actor } kreira ulogu { $role }

audit-role-update = { $actor } mijenja ulogu { $role }

audit-role-delete = { $actor } briše ulogu { $role }

audit-member-role-give = { $actor } dodjeljuje ulogu { $role } (član: { $member })

audit-member-role-take = { $actor } oduzima ulogu { $role } (član: { $member })

audit-member-roles-update = { $actor } mijenja uloge koje ima { $member }

audit-member-ban = { $actor } banuje člana { $member }

audit-member-unban = { $actor } skida ban članu { $member }

audit-banlist-update = { $actor } mijenja listu banovanih

audit-member-kick = { $actor } izbacuje člana { $member }

audit-member-timeout = { $actor } ušutkava člana { $member }

audit-member-timeout-until = { $actor } ušutkava člana { $member } do { $until }

audit-member-timeout-remove = { $actor } ukida ušutkavanje članu { $member }

audit-nick-set-own = { $actor } mijenja svoj nadimak u { $nick }

audit-nick-set = { $actor } postavlja nadimak { $nick } članu { $member }

audit-nick-remove-own = { $actor } uklanja svoj nadimak

audit-nick-remove = { $actor } uklanja nadimak članu { $member }

audit-channel-create = { $actor } kreira kanal { $channel }

audit-channel-create-private = { $actor } kreira privatni kanal { $channel }

audit-channel-create-voice = { $actor } kreira glasovni kanal { $channel }

audit-channel-create-private-voice = { $actor } kreira privatni glasovni kanal { $channel }

audit-channel-update = { $actor } mijenja kanal { $channel }

audit-channel-delete = { $actor } briše kanal { $channel }

audit-category-create = { $actor } kreira kategoriju { $category }

audit-category-update = { $actor } mijenja kategoriju { $category }

audit-category-delete = { $actor } briše kategoriju { $category }

audit-overwrite-create = { $actor } postavlja dozvole za { $target } u { $channel }

audit-overwrite-update = { $actor } mijenja dozvole za { $target } u { $channel }

audit-overwrite-delete = { $actor } poništava dozvole za { $target } u { $channel }

audit-channel-sync = { $actor } usklađuje kanal { $channel } s kategorijom { $category }

audit-channel-unsync = { $actor } prekida usklađenost kanala { $channel } s kategorijom

audit-message-pin = { $actor } kači poruku u { $channel } (autor: { $author })

audit-message-unpin = { $actor } skida zakačenu poruku u { $channel } (autor: { $author })

audit-pins-update = { $actor } mijenja zakačene poruke u { $channel }

audit-message-delete = { $actor } briše poruku u { $channel } (autor: { $author })

audit-invite-create = { $count ->
    [1] { $actor } kreira pozivni link
    [one] { $actor } kreira { $count } pozivni link
    [few] { $actor } kreira { $count } pozivna linka
   *[other] { $actor } kreira { $count } pozivnih linkova
}

audit-invite-delete = { $count ->
    [1] { $actor } opoziva pozivni link
    [one] { $actor } opoziva { $count } pozivni link
    [few] { $actor } opoziva { $count } pozivna linka
   *[other] { $actor } opoziva { $count } pozivnih linkova
}

audit-keys-lockdown = { $actor } zaključava zajednicu i mijenja njene ključeve

audit-keys-rotate = { $actor } mijenja ključeve zajednice

audit-voice-mute = { $actor } isključuje mikrofon članu { $member } u { $channel }

audit-voice-unmute = { $actor } uključuje mikrofon članu { $member } u { $channel }

audit-voice-deafen = { $actor } isključuje zvuk članu { $member } u { $channel }

audit-voice-undeafen = { $actor } uključuje zvuk članu { $member } u { $channel }

audit-voice-move = { $actor } premješta člana { $member } u { $channel }

audit-voice-disconnect = { $actor } prekida vezu članu { $member } u { $channel }

audit-unknown = { $actor } unosi izmjenu

audit-view-chat = Tekst

audit-view-voice = Glas

audit-view-forum = Forum

audit-colour-none = bez boje

audit-detail-rename = Naziv: { $old } → { $new }

audit-detail-name = Naziv: { $new }

audit-detail-description = Opis je promijenjen

audit-detail-description-removed = Opis je uklonjen

audit-detail-topic = Tema: { $topic }

audit-detail-topic-removed = Tema je uklonjena

audit-detail-icon-added = Dodana je ikona

audit-detail-icon-removed = Ikona je uklonjena

audit-detail-icon-changed = Ikona je promijenjena

audit-detail-banner-added = Dodan je baner

audit-detail-banner-removed = Baner je uklonjen

audit-detail-banner-changed = Baner je promijenjen

audit-detail-landing = Novi članovi počinju u { $channel }

audit-detail-landing-default = Novi članovi počinju u zadanom kanalu

audit-detail-system-off = Isključene su poruke o dolasku i odlasku članova

audit-detail-system = Poruke o dolasku i odlasku članova idu u { $channel }

audit-detail-system-default = Poruke o dolasku i odlasku članova idu u zadani kanal

audit-detail-relay-added = Dodan je relej { $relay }

audit-detail-relay-removed = Uklonjen je relej { $relay }

audit-detail-voice-relay-added = Dodan je glasovni relej { $relay }

audit-detail-voice-relay-removed = Uklonjen je glasovni relej { $relay }

audit-detail-recolour = Boja: { $old } → { $new }

audit-detail-colour = Boja: { $new }

audit-detail-permissions = Dozvole: { $list }

audit-detail-granted = Dodijeljeno: { $list }

audit-detail-revoked = Oduzeto: { $list }

audit-detail-allowed = Dozvoljeno: { $list }

audit-detail-unallowed = Više nije dozvoljeno: { $list }

audit-detail-denied = Zabranjeno: { $list }

audit-detail-undenied = Više nije zabranjeno: { $list }

audit-detail-position = Promijenjeno mjesto na listi

audit-detail-display = Prikazuje se zasebno na listi članova

audit-detail-display-off = Više se ne prikazuje zasebno na listi članova

audit-detail-mentionable = Svi je mogu spomenuti

audit-detail-mentionable-off = Više je ne mogu svi spomenuti

audit-detail-view = Vrsta: { $old } → { $new }

audit-detail-private = Kanal je sada privatan

audit-detail-moved = Premješteno u kategoriju { $category }

audit-detail-uncategorised = Izdvojeno iz kategorije

audit-detail-role-added = Dodana uloga { $role }

audit-detail-role-removed = Uklonjena uloga { $role }

audit-detail-no-roles = Nema nijednu ulogu

audit-detail-roles = Uloge: { $roles }

audit-detail-renick = Nadimak: { $old } → { $new }

audit-detail-nick-removed = Prijašnji nadimak: { $old }

audit-detail-no-bans = Niko nije banovan

audit-detail-bans = Banovani: { $members }

audit-detail-partial = Raniji podaci su sažeti pri zamjeni ključeva zajednice, pa se ne zna šta je ova izmjena promijenila.

audit-just-now = Upravo sada

audit-minutes-ago = { $count ->
    [1] Prije minutu
    [one] Prije { $count } minutu
    [few] Prije { $count } minute
   *[other] Prije { $count } minuta
}

audit-today-at = Danas u { $time }

audit-yesterday-at = Jučer u { $time }
