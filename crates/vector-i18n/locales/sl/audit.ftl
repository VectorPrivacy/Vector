### sl: machine-drafted, awaiting review by native speakers.

audit-family-all = Vsa dejanja

audit-family-community = Skupnost

audit-family-roles = Vloge

audit-family-members = Člani

audit-family-channels = Kanali

audit-family-messages = Sporočila

audit-family-voice = Glas

audit-someone = Nekdo

audit-deleted-role = izbrisana vloga

audit-private-channel = zasebni kanal

audit-unknown-category = kategorija

audit-permission-unknown = Dovoljenje { $bit }

audit-community-create = { $actor }: skupnost ustvarjena

audit-community-update = { $actor }: skupnost posodobljena

audit-roles-activate = { $actor }: skupnost preklopljena na nove vloge

audit-everyone-update = { $actor }: spremenjena dovoljenja vloge { $role }

audit-role-create = { $actor }: ustvarjena vloga { $role }

audit-role-update = { $actor }: posodobljena vloga { $role }

audit-role-delete = { $actor }: izbrisana vloga { $role }

audit-member-role-give = { $actor }: { $member } dobi vlogo { $role }

audit-member-role-take = { $actor }: { $member } izgubi vlogo { $role }

audit-member-roles-update = { $actor }: spremenjene vloge člana { $member }

audit-member-ban = { $actor }: izobčen član { $member }

audit-member-unban = { $actor }: preklicano izobčenje člana { $member }

audit-banlist-update = { $actor }: posodobljen seznam izobčenih

audit-member-kick = { $actor }: izključen član { $member }

audit-member-timeout = { $actor }: začasno utišan član { $member }

audit-member-timeout-until = { $actor }: začasno utišan član { $member }, do { $until }

audit-member-timeout-remove = { $actor }: preklicano začasno utišanje člana { $member }

audit-nick-set-own = { $actor }: nov lastni vzdevek { $nick }

audit-nick-set = { $actor }: { $member } dobi vzdevek { $nick }

audit-nick-remove-own = { $actor }: odstranjen lastni vzdevek

audit-nick-remove = { $actor }: odstranjen vzdevek člana { $member }

audit-channel-create = { $actor }: ustvarjen kanal { $channel }

audit-channel-create-private = { $actor }: ustvarjen zasebni kanal { $channel }

audit-channel-create-voice = { $actor }: ustvarjen glasovni kanal { $channel }

audit-channel-create-private-voice = { $actor }: ustvarjen zasebni glasovni kanal { $channel }

audit-channel-update = { $actor }: posodobljen kanal { $channel }

audit-channel-delete = { $actor }: izbrisan kanal { $channel }

audit-category-create = { $actor }: ustvarjena kategorija { $category }

audit-category-update = { $actor }: posodobljena kategorija { $category }

audit-category-delete = { $actor }: izbrisana kategorija { $category }

audit-overwrite-create = { $actor }: v { $channel } nastavljena dovoljenja za { $target }

audit-overwrite-update = { $actor }: v { $channel } spremenjena dovoljenja za { $target }

audit-overwrite-delete = { $actor }: v { $channel } počiščena dovoljenja za { $target }

audit-channel-sync = { $actor }: kanal { $channel } sinhroniziran s kategorijo { $category }

audit-channel-unsync = { $actor }: kanal { $channel } ni več sinhroniziran s svojo kategorijo

audit-message-pin = { $actor }: v kanalu { $channel } pripeto sporočilo, ki ga je poslal član { $author }

audit-message-unpin = { $actor }: v kanalu { $channel } odpeto sporočilo, ki ga je poslal član { $author }

audit-pins-update = { $actor }: spremenjena pripeta sporočila v kanalu { $channel }

audit-message-delete = { $actor }: v kanalu { $channel } izbrisano sporočilo, ki ga je poslal član { $author }

audit-invite-create = { $count ->
    [one] { $actor }: ustvarjena { $count } povabilna povezava
    [two] { $actor }: ustvarjeni { $count } povabilni povezavi
    [few] { $actor }: ustvarjene { $count } povabilne povezave
   *[other] { $actor }: ustvarjenih { $count } povabilnih povezav
}

audit-invite-delete = { $count ->
    [one] { $actor }: preklicana { $count } povabilna povezava
    [two] { $actor }: preklicani { $count } povabilni povezavi
    [few] { $actor }: preklicane { $count } povabilne povezave
   *[other] { $actor }: preklicanih { $count } povabilnih povezav
}

audit-keys-lockdown = { $actor }: skupnost zaklenjena, ključi zamenjani

audit-keys-rotate = { $actor }: zamenjani ključi skupnosti

audit-voice-mute = { $actor }: članu { $member } izklopljen mikrofon v kanalu { $channel }

audit-voice-unmute = { $actor }: članu { $member } vklopljen mikrofon v kanalu { $channel }

audit-voice-deafen = { $actor }: članu { $member } izklopljen zvok v kanalu { $channel }

audit-voice-undeafen = { $actor }: članu { $member } vklopljen zvok v kanalu { $channel }

audit-voice-move = { $actor }: član { $member } premaknjen v kanal { $channel }

audit-voice-disconnect = { $actor }: članu { $member } prekinjena povezava s kanalom { $channel }

audit-unknown = { $actor }: sprememba

audit-view-chat = Besedilo

audit-view-voice = Glas

audit-view-forum = Forum

audit-colour-none = brez

audit-detail-rename = Ime: { $old } → { $new }

audit-detail-name = Ime: { $new }

audit-detail-description = Opis spremenjen

audit-detail-description-removed = Opis odstranjen

audit-detail-topic = Tema: { $topic }

audit-detail-topic-removed = Tema odstranjena

audit-detail-icon-added = Ikona dodana

audit-detail-icon-removed = Ikona odstranjena

audit-detail-icon-changed = Ikona spremenjena

audit-detail-banner-added = Pasica dodana

audit-detail-banner-removed = Pasica odstranjena

audit-detail-banner-changed = Pasica spremenjena

audit-detail-landing = Novi člani začnejo v kanalu { $channel }

audit-detail-landing-default = Novi člani začnejo v privzetem kanalu

audit-detail-system-off = Sporočila o prihodih in odhodih izklopljena

audit-detail-system = Sporočila o prihodih in odhodih gredo v kanal { $channel }

audit-detail-system-default = Sporočila o prihodih in odhodih gredo v privzeti kanal

audit-detail-relay-added = Dodan rele { $relay }

audit-detail-relay-removed = Odstranjen rele { $relay }

audit-detail-voice-relay-added = Dodan glasovni rele { $relay }

audit-detail-voice-relay-removed = Odstranjen glasovni rele { $relay }

audit-detail-recolour = Barva: { $old } → { $new }

audit-detail-colour = Barva: { $new }

audit-detail-permissions = Dovoljenja: { $list }

audit-detail-granted = Dodeljeno: { $list }

audit-detail-revoked = Odvzeto: { $list }

audit-detail-allowed = Dovoljeno: { $list }

audit-detail-unallowed = Ni več dovoljeno: { $list }

audit-detail-denied = Zavrnjeno: { $list }

audit-detail-undenied = Ni več zavrnjeno: { $list }

audit-detail-position = Premik na seznamu

audit-detail-display = Na seznamu članov prikazana posebej

audit-detail-display-off = Na seznamu članov ni več prikazana posebej

audit-detail-mentionable = Omeni jo lahko kdor koli

audit-detail-mentionable-off = Ne more je več omeniti kdor koli

audit-detail-view = Vrsta: { $old } → { $new }

audit-detail-private = Zdaj zasebno

audit-detail-moved = Premik v kategorijo { $category }

audit-detail-uncategorised = Umik iz kategorije

audit-detail-role-added = Dodana vloga { $role }

audit-detail-role-removed = Odstranjena vloga { $role }

audit-detail-no-roles = Brez vlog

audit-detail-roles = Vloge: { $roles }

audit-detail-renick = Vzdevek: { $old } → { $new }

audit-detail-nick-removed = Prejšnji vzdevek: { $old }

audit-detail-no-bans = Nihče ni izobčen

audit-detail-bans = Izobčeni: { $members }

audit-detail-partial = Starejši zapisi so bili ob zamenjavi ključev skupnosti strnjeni, zato ni znano, kaj natanko je bilo spremenjeno.

audit-just-now = Pravkar

audit-minutes-ago = { $count ->
    [one] Pred { $count } minuto
    [two] Pred { $count } minutama
    [few] Pred { $count } minutami
   *[other] Pred { $count } minutami
}

audit-today-at = Danes ob { $time }

audit-yesterday-at = Včeraj ob { $time }
