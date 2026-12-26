### hu: machine-drafted, awaiting review by native speakers.

audit-family-all = Minden művelet

audit-family-community = Közösség

audit-family-roles = Rangok

audit-family-members = Tagok

audit-family-channels = Csatornák

audit-family-messages = Üzenetek

audit-family-voice = Hang

audit-someone = Valaki

audit-deleted-role = egy törölt rang

audit-private-channel = egy privát csatorna

audit-unknown-category = egy kategória

audit-permission-unknown = { $bit }. jogosultság

audit-community-create = { $actor } létrehozta a közösséget

audit-community-update = { $actor } módosította a közösséget

audit-roles-activate = { $actor } átállította a közösséget az új rangokra

audit-everyone-update = { $actor } módosította egy rang jogosultságait: { $role }

audit-role-create = { $actor } létrehozott egy rangot: { $role }

audit-role-update = { $actor } módosított egy rangot: { $role }

audit-role-delete = { $actor } törölt egy rangot: { $role }

audit-member-role-give = { $actor } rangot adott neki: { $member } · { $role }

audit-member-role-take = { $actor } elvett egy rangot tőle: { $member } · { $role }

audit-member-roles-update = { $actor } módosította a rangjait: { $member }

audit-member-ban = { $actor } kitiltotta: { $member }

audit-member-unban = { $actor } feloldotta a kitiltását: { $member }

audit-banlist-update = { $actor } módosította a kitiltások listáját

audit-member-kick = { $actor } kirúgta: { $member }

audit-member-timeout = { $actor } felfüggesztette: { $member }

audit-member-timeout-until = { $actor } felfüggesztette: { $member } · eddig: { $until }

audit-member-timeout-remove = { $actor } megszüntette a felfüggesztését: { $member }

audit-nick-set-own = { $actor } új becenevet választott magának: { $nick }

audit-nick-set = { $actor } új becenevet adott neki: { $member } · { $nick }

audit-nick-remove-own = { $actor } törölte a saját becenevét

audit-nick-remove = { $actor } törölte a becenevét: { $member }

audit-channel-create = { $actor } létrehozott egy csatornát: { $channel }

audit-channel-create-private = { $actor } létrehozott egy privát csatornát: { $channel }

audit-channel-create-voice = { $actor } létrehozott egy hangcsatornát: { $channel }

audit-channel-create-private-voice = { $actor } létrehozott egy privát hangcsatornát: { $channel }

audit-channel-update = { $actor } módosította: { $channel }

audit-channel-delete = { $actor } törölt egy csatornát: { $channel }

audit-category-create = { $actor } létrehozott egy kategóriát: { $category }

audit-category-update = { $actor } módosított egy kategóriát: { $category }

audit-category-delete = { $actor } törölt egy kategóriát: { $category }

audit-overwrite-create = { $actor } jogosultságokat állított be · Kinek: { $target } · Hol: { $channel }

audit-overwrite-update = { $actor } jogosultságokat módosított · Kinek: { $target } · Hol: { $channel }

audit-overwrite-delete = { $actor } törölte az egyedi jogosultságokat · Kinek: { $target } · Hol: { $channel }

audit-channel-sync = { $actor } szinkronizált egy csatornát a kategóriájával: { $channel } → { $category }

audit-channel-unsync = { $actor } leválasztott egy csatornát a kategóriájáról: { $channel }

audit-message-pin = { $actor } kitűzött egy üzenetet · Szerző: { $author } · Hol: { $channel }

audit-message-unpin = { $actor } levett egy kitűzött üzenetet · Szerző: { $author } · Hol: { $channel }

audit-pins-update = { $actor } módosította a kitűzött üzeneteket itt: { $channel }

audit-message-delete = { $actor } törölt egy üzenetet · Szerző: { $author } · Hol: { $channel }

audit-invite-create = { $count ->
    [one] { $actor } létrehozott egy meghívólinket
   *[other] { $actor } létrehozott { $count } meghívólinket
}

audit-invite-delete = { $count ->
    [one] { $actor } visszavont egy meghívólinket
   *[other] { $actor } visszavont { $count } meghívólinket
}

audit-keys-lockdown = { $actor } lezárta a közösséget, és lecserélte a kulcsait

audit-keys-rotate = { $actor } lecserélte a közösség kulcsait

audit-voice-mute = { $actor } elnémította: { $member } · Hol: { $channel }

audit-voice-unmute = { $actor } feloldotta a némítását: { $member } · Hol: { $channel }

audit-voice-deafen = { $actor } süketítette: { $member } · Hol: { $channel }

audit-voice-undeafen = { $actor } feloldotta a süketítését: { $member } · Hol: { $channel }

audit-voice-move = { $actor } áthelyezte: { $member } → { $channel }

audit-voice-disconnect = { $actor } bontotta a kapcsolatát: { $member } · Hol: { $channel }

audit-unknown = { $actor } módosított valamit

audit-view-chat = Szöveg

audit-view-voice = Hang

audit-view-forum = Fórum

audit-colour-none = nincs

audit-detail-rename = Név: { $old } → { $new }

audit-detail-name = Név: { $new }

audit-detail-description = Módosította a leírást

audit-detail-description-removed = Törölte a leírást

audit-detail-topic = Téma: { $topic }

audit-detail-topic-removed = Törölte a témát

audit-detail-icon-added = Hozzáadta az ikont

audit-detail-icon-removed = Eltávolította az ikont

audit-detail-icon-changed = Módosította az ikont

audit-detail-banner-added = Hozzáadta a szalagképet

audit-detail-banner-removed = Eltávolította a szalagképet

audit-detail-banner-changed = Módosította a szalagképet

audit-detail-landing = Az új tagok itt kezdenek: { $channel }

audit-detail-landing-default = Az új tagok az alapértelmezett csatornán kezdenek

audit-detail-system-off = Kikapcsolta a belépési és kilépési üzeneteket

audit-detail-system = A belépési és kilépési üzenetek ide érkeznek: { $channel }

audit-detail-system-default = A belépési és kilépési üzenetek az alapértelmezett csatornára érkeznek

audit-detail-relay-added = Hozzáadott egy relét: { $relay }

audit-detail-relay-removed = Eltávolított egy relét: { $relay }

audit-detail-voice-relay-added = Hozzáadott egy hangrelét: { $relay }

audit-detail-voice-relay-removed = Eltávolított egy hangrelét: { $relay }

audit-detail-recolour = Szín: { $old } → { $new }

audit-detail-colour = Szín: { $new }

audit-detail-permissions = Jogosultságok: { $list }

audit-detail-granted = Megadva: { $list }

audit-detail-revoked = Visszavonva: { $list }

audit-detail-allowed = Engedélyezve: { $list }

audit-detail-unallowed = Már nincs engedélyezve: { $list }

audit-detail-denied = Megtagadva: { $list }

audit-detail-undenied = Már nincs megtagadva: { $list }

audit-detail-position = Áthelyezte a listában

audit-detail-display = Külön csoportban jelenik meg a taglistán

audit-detail-display-off = Már nem jelenik meg külön csoportban a taglistán

audit-detail-mentionable = Bárki megemlítheti

audit-detail-mentionable-off = Már nem említheti meg bárki

audit-detail-view = Típus: { $old } → { $new }

audit-detail-private = Privátra állította

audit-detail-moved = Új kategóriája: { $category }

audit-detail-uncategorised = Kikerült a kategóriájából

audit-detail-role-added = Hozzáadva: { $role }

audit-detail-role-removed = Elvéve: { $role }

audit-detail-no-roles = Nincs rangja

audit-detail-roles = Rangjai: { $roles }

audit-detail-renick = Becenév: { $old } → { $new }

audit-detail-nick-removed = Korábban: { $old }

audit-detail-no-bans = Senki sincs kitiltva

audit-detail-bans = Kitiltva: { $members }

audit-detail-partial = A közösség kulcsainak cseréjekor a korábbi előzmények összevonva mentődtek, ezért nem tudni, hogy itt pontosan mi változott.

audit-just-now = Az imént

audit-minutes-ago = { $count ->
    [one] Egy perce
   *[other] { $count } perce
}

audit-today-at = Ma { $time }

audit-yesterday-at = Tegnap { $time }
