### af: machine-drafted, awaiting review by native speakers.

audit-family-all = Alle handelinge

audit-family-community = Gemeenskap

audit-family-roles = Rolle

audit-family-members = Lede

audit-family-channels = Kanale

audit-family-messages = Boodskappe

audit-family-voice = Stem

audit-someone = Iemand

audit-deleted-role = ’n uitgeveegde rol

audit-private-channel = ’n privaat kanaal

audit-unknown-category = ’n kategorie

audit-permission-unknown = Toestemming { $bit }

audit-community-create = { $actor } het die gemeenskap geskep

audit-community-update = { $actor } het die gemeenskap bygewerk

audit-roles-activate = { $actor } het die gemeenskap na sy nuwe rolle oorgeskakel

audit-everyone-update = { $actor } het verander wat { $role } mag doen

audit-role-create = { $actor } het die rol { $role } geskep

audit-role-update = { $actor } het die rol { $role } bygewerk

audit-role-delete = { $actor } het die rol { $role } uitgevee

audit-member-role-give = { $actor } het die rol { $role } aan { $member } gegee

audit-member-role-take = { $actor } het { $role } van { $member } weggeneem

audit-member-roles-update = { $actor } het { $member } se rolle verander

audit-member-ban = { $actor } het { $member } verban

audit-member-unban = { $actor } het { $member } se verbanning opgehef

audit-banlist-update = { $actor } het die lys verbannings bygewerk

audit-member-kick = { $actor } het { $member } uitgeskop

audit-member-timeout = { $actor } het { $member } tydelik geskors

audit-member-timeout-until = { $actor } het { $member } tot { $until } geskors

audit-member-timeout-remove = { $actor } het { $member } se skorsing opgehef

audit-nick-set-own = { $actor } het hul eie bynaam na { $nick } verander

audit-nick-set = { $actor } het { $member } se bynaam na { $nick } verander

audit-nick-remove-own = { $actor } het hul eie bynaam verwyder

audit-nick-remove = { $actor } het { $member } se bynaam verwyder

audit-channel-create = { $actor } het die kanaal { $channel } geskep

audit-channel-create-private = { $actor } het die privaat kanaal { $channel } geskep

audit-channel-create-voice = { $actor } het die stemkanaal { $channel } geskep

audit-channel-create-private-voice = { $actor } het die privaat stemkanaal { $channel } geskep

audit-channel-update = { $actor } het { $channel } bygewerk

audit-channel-delete = { $actor } het die kanaal { $channel } uitgevee

audit-category-create = { $actor } het die kategorie { $category } geskep

audit-category-update = { $actor } het die kategorie { $category } bygewerk

audit-category-delete = { $actor } het die kategorie { $category } uitgevee

audit-overwrite-create = { $actor } het toestemmings vir { $target } in { $channel } ingestel

audit-overwrite-update = { $actor } het { $target } se toestemmings in { $channel } verander

audit-overwrite-delete = { $actor } het { $target } se toestemmings in { $channel } verwyder

audit-channel-sync = { $actor } het { $channel } met { $category } gesinkroniseer

audit-channel-unsync = { $actor } het { $channel } van sy kategorie ontkoppel

audit-message-pin = { $actor } het ’n boodskap van { $author } in { $channel } vasgepen

audit-message-unpin = { $actor } het ’n boodskap van { $author } in { $channel } losgemaak

audit-pins-update = { $actor } het die vasgepende boodskappe in { $channel } verander

audit-message-delete = { $actor } het ’n boodskap van { $author } in { $channel } uitgevee

audit-invite-create = { $count ->
    [one] { $actor } het ’n uitnodigingskakel geskep
   *[other] { $actor } het { $count } uitnodigingskakels geskep
}

audit-invite-delete = { $count ->
    [one] { $actor } het ’n uitnodigingskakel herroep
   *[other] { $actor } het { $count } uitnodigingskakels herroep
}

audit-keys-lockdown = { $actor } het die gemeenskap afgesluit en sy sleutels vervang

audit-keys-rotate = { $actor } het die gemeenskap se sleutels vervang

audit-voice-mute = { $actor } het { $member } in { $channel } gedemp

audit-voice-unmute = { $actor } het { $member } in { $channel } ontdemp

audit-voice-deafen = { $actor } het { $member } se klank in { $channel } afgeskakel

audit-voice-undeafen = { $actor } het { $member } se klank in { $channel } weer aangeskakel

audit-voice-move = { $actor } het { $member } na { $channel } geskuif

audit-voice-disconnect = { $actor } het { $member } van { $channel } ontkoppel

audit-unknown = { $actor } het iets verander

audit-view-chat = Teks

audit-view-voice = Stem

audit-view-forum = Forum

audit-colour-none = geen

audit-detail-rename = Naam: { $old } → { $new }

audit-detail-name = Naam: { $new }

audit-detail-description = Het die beskrywing verander

audit-detail-description-removed = Het die beskrywing verwyder

audit-detail-topic = Onderwerp: { $topic }

audit-detail-topic-removed = Het die onderwerp verwyder

audit-detail-icon-added = Het die ikoon bygevoeg

audit-detail-icon-removed = Het die ikoon verwyder

audit-detail-icon-changed = Het die ikoon verander

audit-detail-banner-added = Het die banier bygevoeg

audit-detail-banner-removed = Het die banier verwyder

audit-detail-banner-changed = Het die banier verander

audit-detail-landing = Nuwe lede begin in { $channel }

audit-detail-landing-default = Nuwe lede begin in die verstekkanaal

audit-detail-system-off = Het boodskappe oor wie kom en gaan afgeskakel

audit-detail-system = Boodskappe oor wie kom en gaan verskyn in { $channel }

audit-detail-system-default = Boodskappe oor wie kom en gaan verskyn in die verstekkanaal

audit-detail-relay-added = Het die relê { $relay } bygevoeg

audit-detail-relay-removed = Het die relê { $relay } verwyder

audit-detail-voice-relay-added = Het die stemrelê { $relay } bygevoeg

audit-detail-voice-relay-removed = Het die stemrelê { $relay } verwyder

audit-detail-recolour = Kleur: { $old } → { $new }

audit-detail-colour = Kleur: { $new }

audit-detail-permissions = Toestemmings: { $list }

audit-detail-granted = Toegeken: { $list }

audit-detail-revoked = Herroep: { $list }

audit-detail-allowed = Toegelaat: { $list }

audit-detail-unallowed = Nie meer toegelaat nie: { $list }

audit-detail-denied = Geweier: { $list }

audit-detail-undenied = Nie meer geweier nie: { $list }

audit-detail-position = Het dit in die lys geskuif

audit-detail-display = Word apart in die ledelys gewys

audit-detail-display-off = Word nie meer apart in die ledelys gewys nie

audit-detail-mentionable = Enigiemand kan dit noem

audit-detail-mentionable-off = Nie almal kan dit meer noem nie

audit-detail-view = Tipe: { $old } → { $new }

audit-detail-private = Het dit privaat gemaak

audit-detail-moved = Geskuif na { $category }

audit-detail-uncategorised = Uit sy kategorie geskuif

audit-detail-role-added = { $role } bygevoeg

audit-detail-role-removed = { $role } verwyder

audit-detail-no-roles = Het geen rolle nie

audit-detail-roles = Het { $roles }

audit-detail-renick = Bynaam: { $old } → { $new }

audit-detail-nick-removed = Was { $old }

audit-detail-no-bans = Niemand is verban nie

audit-detail-bans = Verban: { $members }

audit-detail-partial = Wat hiervoor gebeur het, is saamgepers toe die gemeenskap se sleutels vervang is, so ons weet nie wat dit verander het nie.

audit-just-now = Sopas

audit-minutes-ago = { $count ->
    [one] ’n Minuut gelede
   *[other] { $count } minute gelede
}

audit-today-at = Vandag om { $time }

audit-yesterday-at = Gister om { $time }
