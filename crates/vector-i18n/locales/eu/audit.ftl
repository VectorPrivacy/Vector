### eu: machine-drafted, awaiting review by native speakers.

audit-family-all = Ekintza guztiak

audit-family-community = Komunitatea

audit-family-roles = Rolak

audit-family-members = Kideak

audit-family-channels = Kanalak

audit-family-messages = Mezuak

audit-family-voice = Ahotsa

audit-someone = Izen ezezaguneko

audit-deleted-role = ezabatutako rol bat

audit-private-channel = ikusi ezin duzun

audit-unknown-category = izenik gabeko

audit-permission-unknown = { $bit } zenbakiko baimena

audit-community-create = { $actor } kideak komunitatea sortu du

audit-community-update = { $actor } kideak komunitatea eguneratu du

audit-roles-activate = { $actor } kideak komunitatea rol berrietara aldatu du

audit-everyone-update = { $actor } kideak { $role } rolaren baimenak aldatu ditu

audit-role-create = { $actor } kideak rol bat sortu du: { $role }

audit-role-update = { $actor } kideak rol bat eguneratu du: { $role }

audit-role-delete = { $actor } kideak rol bat ezabatu du: { $role }

audit-member-role-give = { $actor } kideak { $member } kideari rol bat eman dio: { $role }

audit-member-role-take = { $actor } kideak { $member } kideari rol bat kendu dio: { $role }

audit-member-roles-update = { $actor } kideak { $member } kidearen rolak aldatu ditu

audit-member-ban = { $actor } kideak { $member } kidea debekatu du

audit-member-unban = { $actor } kideak { $member } kideari debekua kendu dio

audit-banlist-update = { $actor } kideak debekuen zerrenda eguneratu du

audit-member-kick = { $actor } kideak { $member } kidea kanporatu du

audit-member-timeout = { $actor } kideak { $member } kidea aldi baterako isildu du

audit-member-timeout-until = { $actor } kideak { $member } kidea isildu du data honetara arte: { $until }

audit-member-timeout-remove = { $actor } kideak { $member } kideari isilaldia kendu dio

audit-nick-set-own = { $actor } kideak bere ezizena aldatu du: { $nick }

audit-nick-set = { $actor } kideak { $member } kidearen ezizena aldatu du: { $nick }

audit-nick-remove-own = { $actor } kideak bere ezizena kendu du

audit-nick-remove = { $actor } kideak { $member } kidearen ezizena kendu du

audit-channel-create = { $actor } kideak { $channel } kanala sortu du

audit-channel-create-private = { $actor } kideak { $channel } kanal pribatua sortu du

audit-channel-create-voice = { $actor } kideak { $channel } ahots-kanala sortu du

audit-channel-create-private-voice = { $actor } kideak { $channel } ahots-kanal pribatua sortu du

audit-channel-update = { $actor } kideak { $channel } kanala eguneratu du

audit-channel-delete = { $actor } kideak { $channel } kanala ezabatu du

audit-category-create = { $actor } kideak { $category } kategoria sortu du

audit-category-update = { $actor } kideak { $category } kategoria eguneratu du

audit-category-delete = { $actor } kideak { $category } kategoria ezabatu du

audit-overwrite-create = { $actor } kideak baimenak ezarri ditu { $channel } atalean: { $target }

audit-overwrite-update = { $actor } kideak baimenak aldatu ditu { $channel } atalean: { $target }

audit-overwrite-delete = { $actor } kideak baimenak garbitu ditu { $channel } atalean: { $target }

audit-channel-sync = { $actor } kideak { $channel } kanala { $category } kategoriarekin sinkronizatu du

audit-channel-unsync = { $actor } kideak { $channel } kanala bere kategoriatik desinkronizatu du

audit-message-pin = { $actor } kideak { $author } kidearen mezu bat finkatu du { $channel } kanalean

audit-message-unpin = { $actor } kideak { $author } kidearen mezu bat desfinkatu du { $channel } kanalean

audit-pins-update = { $actor } kideak { $channel } kanaleko mezu finkatuak aldatu ditu

audit-message-delete = { $actor } kideak { $author } kidearen mezu bat ezabatu du { $channel } kanalean

audit-invite-create = { $count ->
    [one] { $actor } kideak gonbidapen-esteka bat sortu du
   *[other] { $actor } kideak { $count } gonbidapen-esteka sortu ditu
}

audit-invite-delete = { $count ->
    [one] { $actor } kideak gonbidapen-esteka bat baliogabetu du
   *[other] { $actor } kideak { $count } gonbidapen-esteka baliogabetu ditu
}

audit-keys-lockdown = { $actor } kideak komunitatea blindatu du, eta gakoak berritu ditu

audit-keys-rotate = { $actor } kideak komunitatearen gakoak berritu ditu

audit-voice-mute = { $actor } kideak { $member } kidea mututu du { $channel } kanalean

audit-voice-unmute = { $actor } kideak { $member } kideari mikrofonoa itzuli dio { $channel } kanalean

audit-voice-deafen = { $actor } kideak { $member } kidea gortu du { $channel } kanalean

audit-voice-undeafen = { $actor } kideak { $member } kideari soinua itzuli dio { $channel } kanalean

audit-voice-move = { $actor } kideak { $member } kidea { $channel } kanalera mugitu du

audit-voice-disconnect = { $actor } kideak { $member } kidea { $channel } kanaletik deskonektatu du

audit-unknown = { $actor } kideak aldaketa bat egin du

audit-view-chat = Testua

audit-view-voice = Ahotsa

audit-view-forum = Foroa

audit-colour-none = kolorerik ez

audit-detail-rename = Izena: { $old } → { $new }

audit-detail-name = Izena: { $new }

audit-detail-description = Deskribapena aldatu da

audit-detail-description-removed = Deskribapena kendu da

audit-detail-topic = Gaia: { $topic }

audit-detail-topic-removed = Gaia kendu da

audit-detail-icon-added = Ikonoa gehitu da

audit-detail-icon-removed = Ikonoa kendu da

audit-detail-icon-changed = Ikonoa aldatu da

audit-detail-banner-added = Goiburuko irudia gehitu da

audit-detail-banner-removed = Goiburuko irudia kendu da

audit-detail-banner-changed = Goiburuko irudia aldatu da

audit-detail-landing = Kide berriak { $channel } kanalean hasten dira

audit-detail-landing-default = Kide berriak kanal lehenetsian hasten dira

audit-detail-system-off = Sarrera- eta irteera-mezuak desaktibatu dira

audit-detail-system = Sarrera- eta irteera-mezuak { $channel } kanalera doaz

audit-detail-system-default = Sarrera- eta irteera-mezuak kanal lehenetsira doaz

audit-detail-relay-added = Gehitutako errelea: { $relay }

audit-detail-relay-removed = Kendutako errelea: { $relay }

audit-detail-voice-relay-added = Gehitutako ahots-errelea: { $relay }

audit-detail-voice-relay-removed = Kendutako ahots-errelea: { $relay }

audit-detail-recolour = Kolorea: { $old } → { $new }

audit-detail-colour = Kolorea: { $new }

audit-detail-permissions = Baimenak: { $list }

audit-detail-granted = Emandako baimenak: { $list }

audit-detail-revoked = Kendutako baimenak: { $list }

audit-detail-allowed = Baimenduta: { $list }

audit-detail-unallowed = Jada ez dago baimenduta: { $list }

audit-detail-denied = Ukatuta: { $list }

audit-detail-undenied = Jada ez dago ukatuta: { $list }

audit-detail-position = Lekuz aldatu da zerrendan

audit-detail-display = Bereizita agertzen da kideen zerrendan

audit-detail-display-off = Jada ez da bereizita agertzen kideen zerrendan

audit-detail-mentionable = Edonork aipa dezake

audit-detail-mentionable-off = Jada ezin du edonork aipatu

audit-detail-view = Mota: { $old } → { $new }

audit-detail-private = Pribatu bihurtu da

audit-detail-moved = { $category } kategoriara mugitu da

audit-detail-uncategorised = Kategoriatik atera da

audit-detail-role-added = Gehitutako rola: { $role }

audit-detail-role-removed = Kendutako rola: { $role }

audit-detail-no-roles = Ez du rolik

audit-detail-roles = Rolak: { $roles }

audit-detail-renick = Ezizena: { $old } → { $new }

audit-detail-nick-removed = Lehengo ezizena: { $old }

audit-detail-no-bans = Ez dago inor debekatuta

audit-detail-bans = Debekatuta: { $members }

audit-detail-partial = Honen aurreko erregistroak trinkotu egin ziren komunitatearen gakoak berritzean; horregatik, ez dakigu zer aldatu zen.

audit-just-now = Oraintxe

audit-minutes-ago = { $count ->
    [one] Duela minutu bat
   *[other] Duela { $count } minutu
}

audit-today-at = Gaur, { $time }

audit-yesterday-at = Atzo, { $time }
