### sr-Latn: machine-drafted, awaiting review by native speakers.

audit-family-all = Sve radnje

audit-family-community = Zajednica

audit-family-roles = Uloge

audit-family-members = Članovi

audit-family-channels = Kanali

audit-family-messages = Poruke

audit-family-voice = Glas

audit-someone = Neko

audit-deleted-role = obrisana uloga

audit-private-channel = privatni kanal

audit-unknown-category = kategorija

audit-permission-unknown = Dozvola { $bit }

audit-community-create = { $actor } pravi zajednicu

audit-community-update = { $actor } menja podatke o zajednici

audit-roles-activate = { $actor } prebacuje zajednicu na nove uloge

audit-everyone-update = { $actor } menja šta sme uloga { $role }

audit-role-create = { $actor } pravi ulogu { $role }

audit-role-update = { $actor } menja ulogu { $role }

audit-role-delete = { $actor } briše ulogu { $role }

audit-member-role-give = { $actor } dodeljuje ulogu { $role } članu { $member }

audit-member-role-take = { $actor } oduzima ulogu { $role } članu { $member }

audit-member-roles-update = { $actor } menja uloge koje ima { $member }

audit-member-ban = { $actor } banuje člana { $member }

audit-member-unban = { $actor } skida ban članu { $member }

audit-banlist-update = { $actor } menja listu banovanih

audit-member-kick = { $actor } izbacuje člana { $member }

audit-member-timeout = { $actor } ućutkava člana { $member }

audit-member-timeout-until = { $actor } ućutkava člana { $member } do { $until }

audit-member-timeout-remove = { $actor } ukida ućutkavanje članu { $member }

audit-nick-set-own = { $actor } menja svoj nadimak u { $nick }

audit-nick-set = { $actor } postavlja nadimak { $nick } članu { $member }

audit-nick-remove-own = { $actor } uklanja svoj nadimak

audit-nick-remove = { $actor } uklanja nadimak članu { $member }

audit-channel-create = { $actor } pravi kanal { $channel }

audit-channel-create-private = { $actor } pravi privatni kanal { $channel }

audit-channel-create-voice = { $actor } pravi glasovni kanal { $channel }

audit-channel-create-private-voice = { $actor } pravi privatni glasovni kanal { $channel }

audit-channel-update = { $actor } menja kanal { $channel }

audit-channel-delete = { $actor } briše kanal { $channel }

audit-category-create = { $actor } pravi kategoriju { $category }

audit-category-update = { $actor } menja kategoriju { $category }

audit-category-delete = { $actor } briše kategoriju { $category }

audit-overwrite-create = { $actor } postavlja dozvole za { $target } ({ $channel })

audit-overwrite-update = { $actor } menja dozvole za { $target } ({ $channel })

audit-overwrite-delete = { $actor } poništava dozvole za { $target } ({ $channel })

audit-channel-sync = { $actor } usklađuje kanal { $channel } sa kategorijom { $category }

audit-channel-unsync = { $actor } odvaja dozvole kanala { $channel } od kategorije

audit-message-pin = { $actor } kači poruku u kanalu { $channel } (autor: { $author })

audit-message-unpin = { $actor } otkačuje poruku u kanalu { $channel } (autor: { $author })

audit-pins-update = { $actor } menja zakačene poruke u kanalu { $channel }

audit-message-delete = { $actor } briše poruku u kanalu { $channel } (autor: { $author })

audit-invite-create = { $count ->
    [1] { $actor } pravi link pozivnice
    [one] { $actor } pravi { $count } pozivnicu
    [few] { $actor } pravi { $count } pozivnice
   *[other] { $actor } pravi { $count } pozivnica
}

audit-invite-delete = { $count ->
    [1] { $actor } opoziva link pozivnice
    [one] { $actor } opoziva { $count } pozivnicu
    [few] { $actor } opoziva { $count } pozivnice
   *[other] { $actor } opoziva { $count } pozivnica
}

audit-keys-lockdown = { $actor } zaključava zajednicu i menja njene ključeve

audit-keys-rotate = { $actor } menja ključeve zajednice

audit-voice-mute = { $actor } isključuje mikrofon članu { $member } u kanalu { $channel }

audit-voice-unmute = { $actor } uključuje mikrofon članu { $member } u kanalu { $channel }

audit-voice-deafen = { $actor } isključuje zvuk članu { $member } u kanalu { $channel }

audit-voice-undeafen = { $actor } uključuje zvuk članu { $member } u kanalu { $channel }

audit-voice-move = { $actor } premešta člana { $member } u kanal { $channel }

audit-voice-disconnect = { $actor } izbacuje člana { $member } iz poziva u kanalu { $channel }

audit-unknown = { $actor } unosi izmenu

audit-view-chat = Tekst

audit-view-voice = Glas

audit-view-forum = Forum

audit-colour-none = bez boje

audit-detail-rename = Naziv: { $old } → { $new }

audit-detail-name = Naziv: { $new }

audit-detail-description = Opis je promenjen

audit-detail-description-removed = Opis je uklonjen

audit-detail-topic = Tema: { $topic }

audit-detail-topic-removed = Tema je uklonjena

audit-detail-icon-added = Dodata je ikonica

audit-detail-icon-removed = Ikonica je uklonjena

audit-detail-icon-changed = Ikonica je promenjena

audit-detail-banner-added = Dodat je baner

audit-detail-banner-removed = Baner je uklonjen

audit-detail-banner-changed = Baner je promenjen

audit-detail-landing = Novi članovi počinju u kanalu { $channel }

audit-detail-landing-default = Novi članovi počinju u podrazumevanom kanalu

audit-detail-system-off = Isključene su poruke o dolasku i odlasku članova

audit-detail-system = Poruke o dolasku i odlasku članova idu u kanal { $channel }

audit-detail-system-default = Poruke o dolasku i odlasku članova idu u podrazumevani kanal

audit-detail-relay-added = Dodat je relej { $relay }

audit-detail-relay-removed = Uklonjen je relej { $relay }

audit-detail-voice-relay-added = Dodat je glasovni relej { $relay }

audit-detail-voice-relay-removed = Uklonjen je glasovni relej { $relay }

audit-detail-recolour = Boja: { $old } → { $new }

audit-detail-colour = Boja: { $new }

audit-detail-permissions = Dozvole: { $list }

audit-detail-granted = Dodeljeno: { $list }

audit-detail-revoked = Oduzeto: { $list }

audit-detail-allowed = Dozvoljeno: { $list }

audit-detail-unallowed = Više nije dozvoljeno: { $list }

audit-detail-denied = Zabranjeno: { $list }

audit-detail-undenied = Više nije zabranjeno: { $list }

audit-detail-position = Promenjeno je mesto na listi

audit-detail-display = Prikazuje se zasebno na listi članova

audit-detail-display-off = Više se ne prikazuje zasebno na listi članova

audit-detail-mentionable = Svako može da je pomene

audit-detail-mentionable-off = Više ne može svako da je pomene

audit-detail-view = Vrsta: { $old } → { $new }

audit-detail-private = Kanal je sada privatan

audit-detail-moved = Premešteno u kategoriju { $category }

audit-detail-uncategorised = Izvučeno iz kategorije

audit-detail-role-added = Dodata uloga { $role }

audit-detail-role-removed = Uklonjena uloga { $role }

audit-detail-no-roles = Bez ijedne uloge

audit-detail-roles = Uloge: { $roles }

audit-detail-renick = Nadimak: { $old } → { $new }

audit-detail-nick-removed = Prethodni nadimak: { $old }

audit-detail-no-bans = Niko nije banovan

audit-detail-bans = Banovani: { $members }

audit-detail-partial = Stariji podaci su sažeti pri zameni ključeva zajednice, pa se ne zna šta je ova izmena promenila.

audit-just-now = Upravo sada

audit-minutes-ago = { $count ->
    [1] Pre minut
    [one] Pre { $count } minut
    [few] Pre { $count } minuta
   *[other] Pre { $count } minuta
}

audit-today-at = Danas u { $time }

audit-yesterday-at = Juče u { $time }
