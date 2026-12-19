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

audit-community-update = { $actor } frissítette a közösséget

audit-roles-activate = { $actor } átváltotta a közösséget az új rangokra

audit-everyone-update = { $actor } módosította, mit tehet a(z) { $role }

audit-role-create = { $actor } létrehozta a(z) { $role } rangot

audit-role-update = { $actor } frissítette a(z) { $role } rangot

audit-role-delete = { $actor } törölte a(z) { $role } rangot

audit-member-role-give = { $actor } odaadta a(z) { $role } rangot neki: { $member }

audit-member-role-take = { $actor } elvette a(z) { $role } rangot tőle: { $member }

audit-member-roles-update = { $actor } módosította { $member } rangjait

audit-member-ban = { $actor } kitiltotta: { $member }

audit-member-unban = { $actor } feloldotta a kitiltását: { $member }

audit-banlist-update = { $actor } frissítette a tiltólistát

audit-member-kick = { $actor } kirúgta: { $member }

audit-member-timeout = { $actor } időkorlátozta: { $member }

audit-member-timeout-until = { $actor } időkorlátozta: { $member } eddig: { $until }

audit-member-timeout-remove = { $actor } feloldotta { $member } időkorlátozását

audit-nick-set-own = { $actor } a beceneve erre változtatta: { $nick }

audit-nick-set = { $actor } { $member } becenevét erre állította: { $nick }

audit-nick-remove-own = { $actor } eltávolította a becenevét

audit-nick-remove = { $actor } eltávolította { $member } becenevét

audit-channel-create = { $actor } létrehozta a(z) { $channel } csatornát

audit-channel-create-private = { $actor } létrehozta a(z) { $channel } privát csatornát

audit-channel-create-voice = { $actor } létrehozta a(z) { $channel } hangcsatornát

audit-channel-create-private-voice = { $actor } létrehozta a(z) { $channel } privát hangcsatornát

audit-channel-update = { $actor } frissítette: { $channel }

audit-channel-delete = { $actor } törölte a(z) { $channel } csatornát

audit-category-create = { $actor } létrehozta a(z) { $category } kategóriát

audit-category-update = { $actor } frissítette a(z) { $category } kategóriát

audit-category-delete = { $actor } törölte a(z) { $category } kategóriát

audit-overwrite-create = { $actor } jogosultságokat állított be ennek: { $target } itt: { $channel }

audit-overwrite-update = { $actor } módosította { $target } jogosultságait itt: { $channel }

audit-overwrite-delete = { $actor } törölte { $target } jogosultságait itt: { $channel }

audit-channel-sync = { $actor } szinkronizálta a(z) { $channel } csatornát ezzel: { $category }

audit-channel-unsync = { $actor } leválasztotta a(z) { $channel } csatornát a kategóriájáról

audit-message-pin = { $actor } kitűzte { $author } egy üzenetét itt: { $channel }

audit-message-unpin = { $actor } levette { $author } egy üzenetét a kitűzöttek közül itt: { $channel }

audit-pins-update = { $actor } módosította a kitűzéseket itt: { $channel }

audit-message-delete = { $actor } törölte { $author } egy üzenetét itt: { $channel }

audit-invite-create = { $count ->
    [one] { $actor } létrehozott egy meghívó linket
   *[other] { $actor } létrehozott { $count } meghívó linket
}

audit-invite-delete = { $count ->
    [one] { $actor } visszavont egy meghívó linket
   *[other] { $actor } visszavont { $count } meghívó linket
}

audit-keys-lockdown = { $actor } lezárta a közösséget és elforgatta a kulcsait

audit-keys-rotate = { $actor } elforgatta a közösség kulcsait

audit-voice-mute = { $actor } elnémította: { $member } itt: { $channel }

audit-voice-unmute = { $actor } feloldotta a némítását: { $member } itt: { $channel }

audit-voice-deafen = { $actor } megsüketítette: { $member } itt: { $channel }

audit-voice-undeafen = { $actor } feloldotta a süketítését: { $member } itt: { $channel }

audit-voice-move = { $actor } áthelyezte: { $member } ide: { $channel }

audit-voice-disconnect = { $actor } lecsatlakoztatta: { $member } innen: { $channel }

audit-unknown = { $actor } módosított valamit

audit-view-chat = Szöveg

audit-view-voice = Hang

audit-view-forum = Fórum

audit-colour-none = nincs

audit-detail-rename = Név: { $old } → { $new }

audit-detail-name = Név: { $new }

audit-detail-description = Módosította a leírást

audit-detail-description-removed = Eltávolította a leírást

audit-detail-topic = Téma: { $topic }

audit-detail-topic-removed = Eltávolította a témát

audit-detail-icon-added = Hozzáadta az ikont

audit-detail-icon-removed = Eltávolította az ikont

audit-detail-icon-changed = Módosította az ikont

audit-detail-banner-added = Hozzáadta a szalagképet

audit-detail-banner-removed = Eltávolította a szalagképet

audit-detail-banner-changed = Módosította a szalagképet

audit-detail-landing = Az új tagok itt kezdenek: { $channel }

audit-detail-landing-default = Az új tagok az alapértelmezett csatornán kezdenek

audit-detail-system-off = Kikapcsolta a csatlakozási és kilépési üzeneteket

audit-detail-system = A csatlakozási és kilépési üzenetek ide mennek: { $channel }

audit-detail-system-default = A csatlakozási és kilépési üzenetek az alapértelmezett csatornára mennek

audit-detail-relay-added = Hozzáadta a relét: { $relay }

audit-detail-relay-removed = Eltávolította a relét: { $relay }

audit-detail-voice-relay-added = Hozzáadta a hangrelét: { $relay }

audit-detail-voice-relay-removed = Eltávolította a hangrelét: { $relay }

audit-detail-recolour = Szín: { $old } → { $new }

audit-detail-colour = Szín: { $new }

audit-detail-permissions = Jogosultságok: { $list }

audit-detail-granted = Megadva: { $list }

audit-detail-revoked = Visszavonva: { $list }

audit-detail-allowed = Engedélyezve: { $list }

audit-detail-unallowed = Már nem engedélyezett: { $list }

audit-detail-denied = Megtagadva: { $list }

audit-detail-undenied = Már nem megtagadott: { $list }

audit-detail-position = Áthelyezte a listában

audit-detail-display = Külön látszik a taglistában

audit-detail-display-off = Már nem látszik külön a taglistában

audit-detail-mentionable = Bárki említheti

audit-detail-mentionable-off = Már nem említheti mindenki

audit-detail-view = Típus: { $old } → { $new }

audit-detail-private = Privátra állította

audit-detail-moved = Áthelyezve ide: { $category }

audit-detail-uncategorised = Kikerült a kategóriájából

audit-detail-role-added = Hozzáadva: { $role }

audit-detail-role-removed = Elvéve: { $role }

audit-detail-no-roles = Nincs rangja

audit-detail-roles = Rangjai: { $roles }

audit-detail-renick = Becenév: { $old } → { $new }

audit-detail-nick-removed = Korábban: { $old }

audit-detail-no-bans = Senki sincs kitiltva

audit-detail-bans = Kitiltva: { $members }

audit-detail-partial = Ami ez előtt volt, tömörítve lett a közösség kulcsainak forgatásakor, így nem ismert, mit módosított.

audit-just-now = Épp most

audit-minutes-ago = { $count ->
    [one] Egy perce
   *[other] { $count } perce
}

audit-today-at = Ma { $time }

audit-yesterday-at = Tegnap { $time }
